//! 독립 한컴 Print로 확인한 선언 글꼴과 꾸밈의 전진폭.
//!
//! HWP3 원본과 굵게 속성만 제거한 대조군의 세 크기(30/32/52pt)에서
//! 휴먼명조의 굵은 한글은 일반 전진보다 약 5% 넓다. 표시할 TTF의
//! 윤곽선 폭을 바꾸지 않고 글자 사이의 전진에만 반영한다.

pub(super) mod tracking;

use super::style_resolver::ResolvedStyleSet;
use super::{LatinSlotMetrics, TextStyle};
use crate::model::document::Document;
use crate::model::style::NativeFontProgram;
use tracking::is_verified_family;

pub(crate) const HUMAN_HFT_METRIC_FACE: &str = "HumanMyeongJo-HFT";
/// 인쇄 환경이 H2HDRM 6.00을 선언한 HY헤드라인M의 측정 이름.
pub(crate) const HEADLINE_600_METRIC_FACE: &str = "HYHeadLine-Medium-6.00";
pub(crate) const HANYANG_HFT_METRIC_FACE: &str = "한양신명조 (HFT)";
// 실제 표시 family나 파일 이름이 아닌, HWP 꾸밈의 측정 계약 식별자다.
const MALGUN_BOLD_DECORATION_METRIC_FACE: &str = "MalgunGothic-HancomBoldDecoration";
pub(crate) const HUMAN_BOLD_DECORATION_METRIC_FACE: &str = "HumanMyeongJo-HancomBoldDecoration";

/// 같은 원본 HFT 프로그램의 2020·2024 Print에서 확인된 굵기 전진이다.
/// 실제 공급 프로그램의 소유 확인은 글리프 측정 단계에서 별도로 수행한다.
pub(crate) fn has_verified_hft_bold_tracking_source(face: &crate::model::style::Font) -> bool {
    !face.is_embedded && face.alt_type == 2 && is_verified_family(&face.name)
}

pub(crate) fn select_native_programs(document: &Document, styles: &mut ResolvedStyleSet) {
    use crate::model::provenance::SourceFormat;
    let source_format = document.provenance.format;
    if !matches!(
        source_format,
        SourceFormat::Hwp3 | SourceFormat::Hwp5 | SourceFormat::Hwpx
    ) {
        return;
    }
    let modern_hwpx = document.layout_profile().hwpx_stored_layout()
        && document
            .provenance
            .hancom_save_major
            .is_some_and(|major| major >= 11);
    for (shape, style) in document
        .doc_info
        .char_shapes
        .iter()
        .zip(&mut styles.char_styles)
    {
        for (lang, &font_id) in shape.font_ids.iter().enumerate() {
            let face = document
                .doc_info
                .font_faces
                .get(lang)
                .and_then(|faces| faces.get(font_id as usize));
            // HWP3의 독립 Print에서 별도로 선언한 반각 영문 원본(명조·고딕·산세리프)은
            // 한글 슬롯의 좁은 ASCII 구두점보다 영문 원본의 반각을 쓴다.
            if source_format == SourceFormat::Hwp3
                && lang == 1
                && face.is_some_and(|font| fixed_ascii_face(Some(font.name.as_str())))
                && document.doc_info.font_faces[0]
                    .get(shape.font_ids[0] as usize)
                    .zip(face)
                    .is_some_and(|(hangul, latin)| hangul.name != latin.name)
            {
                style.ascii_punct_latin_slot = true;
            }
            // HWP3 글꼴 목록에는 유형이 없다. 확인된 원본 HFT 이름만
            // HFT의 굵기 전진 계약에 연결한다.
            if source_format == SourceFormat::Hwp3
                && face.is_some_and(|face| {
                    face.alt_type == 0
                        && !face.is_embedded
                        && super::font_rule_layout_name_projection::find_font_rule_layout_name(
                            "rust-style-resolution.hft",
                            &face.name,
                            lang,
                        )
                        .is_some()
                })
            {
                style.font_families_source_hft[lang] = true;
            }
            if let Some(face) = face.filter(|face| !face.is_embedded) {
                style.hanyang_fallback_ink[lang] = modern_hwpx
                    && shape.bold
                    && !shape.italic
                    && face.alt_type == 2
                    && face.name == "한양신명조"
                    && face.native_program.is_none()
                    && face.subst_font.is_none();
                let metric_face = match face.native_program {
                    Some(NativeFontProgram::HumanMyeongJo) => Some(HUMAN_HFT_METRIC_FACE),
                    Some(NativeFontProgram::HanyangSinMyeongJo) => Some(HANYANG_HFT_METRIC_FACE),
                    None if source_format == SourceFormat::Hwp3 && face.name == "휴먼명조" => {
                        Some(HUMAN_HFT_METRIC_FACE)
                    }
                    // 현대 HWPX의 한컴 2020 인쇄는 HFT 선언이어도 휴먼명조
                    // TrueType으로 한글을 출력한다. 굵은 윤곽과 별개로 정체의
                    // 전진을 쓴다. 원본 HFT와 문서가 지정한 대체는 구분한다.
                    None if modern_hwpx
                        && lang == 0
                        && shape.bold
                        && !shape.italic
                        && face.alt_type == 2
                        && face.subst_font.is_none()
                        && face.name == "휴먼명조" =>
                    {
                        Some(HUMAN_BOLD_DECORATION_METRIC_FACE)
                    }
                    None => None,
                };
                if let Some(metric_face) = metric_face {
                    style.font_families_metric_face[lang] = Some(metric_face.to_string());
                }
            }
            // 새 줄 구성에서 사용할 꾸밈 메트릭의 후보를 표시한다. 저장 줄의
            // 실제 굵은 전진에는 적용하지 않으며, 소비자가 줄 메트릭 출처를 함께 전달한다.
            // 독립 2020/2024 Print에서 굵은 숫자의 원점 간격은0.55em이고,
            // 실제 굵은 glyph의 PDF /Widths는0.579em이다. 괄호도 같은 분리다.
            // 명시한 Bold face·임베디드 프로그램·PDF 입력에는 이 계약을 옮기지 않는다.
            if matches!(source_format, SourceFormat::Hwp5 | SourceFormat::Hwpx)
                && shape.bold
                && !shape.italic
                && face.is_some_and(|face| {
                    !face.is_embedded
                        && matches!(
                            face.name.as_str(),
                            "맑은 고딕" | "Malgun Gothic" | "MalgunGothic"
                        )
                })
            {
                style.font_families_metric_face[lang] =
                    Some(MALGUN_BOLD_DECORATION_METRIC_FACE.to_string());
            }
        }
    }
}

/// 한글 2024에서 휴먼명조 원본 HFT 이외의 전진을 사용하는 글자 모양인가.
/// 한글과 영문 슬롯의 원본 형식 및 실제 사용 여부는 호출자가 확인한다.
/// 원 HFT 프로그램은 굵은 한글을 일반 전진보다 약 5% 넓게 전진시킨다(이 모듈 머리말).
/// 한/글 2024 Print 가 같은 선언을 TrueType 휴먼명조로 그리면 그 전진이 없다 —
/// `pdf/issue10187/pps_design_eval_guideline_comparison-2024.pdf` 14쪽의 굵은 13pt
/// `제17조(사전고지의 의무)` 는 `휴먼명조` CID TrueType 이고 한글 원점 간격이 17.2~17.3px
/// (1.00em)이다. 저장 줄은 넓은 전진으로 나뉜 것이라 한/글 2024 는 그 문단을 다시 나눈다
/// (같은 쪽: 저장 `…주관부서의 장은 / 본 지침의…` → Print `…장은 본 / 지침의…`).
pub(crate) fn uses_human_myeongjo_replacement_metrics(style: &TextStyle) -> bool {
    style.hangul2024_layout
        && !style.italic
        && style.metric_font_family.as_deref() != Some(HUMAN_HFT_METRIC_FACE)
        // TrueType을 직접 공급하면 원본 메트릭 이름 대신 CSS 글꼴 목록이 남는다.
        // 뒤에 붙은 대체 글꼴은 저장 당시의 선언이나 전진을 바꾸지 않는다.
        && style.original_glyph_metric_family.as_deref().map_or_else(
            || super::style_resolver::primary_font_name(&style.font_family).trim_matches(['\'', '"']),
            String::as_str,
        ) == "휴먼명조"
}

pub(crate) fn measurement_face(declared: &str) -> &str {
    match declared {
        HUMAN_HFT_METRIC_FACE | HUMAN_BOLD_DECORATION_METRIC_FACE => "HumanMyeongJo",
        HEADLINE_600_METRIC_FACE => "HYHeadLine-Medium",
        MALGUN_BOLD_DECORATION_METRIC_FACE => "Malgun Gothic",
        _ => declared,
    }
}

/// 표시 굵기는 유지하고 원본 꾸밈이 소유하는 전진폭의 굵기만 고른다.
pub(crate) fn measurement_bold(
    declared: &str,
    requested_bold: bool,
    regenerated_font_metrics: bool,
) -> bool {
    requested_bold && !(regenerated_font_metrics && declared == MALGUN_BOLD_DECORATION_METRIC_FACE)
}

/// 원 프로그램의 굵게 속성은 글리프 폭과 별개인 자간을 가진다.
/// 독립 Print의 Type3 /Widths는 일반 폭과 같고 TJ만 약0.05em 더 전진한다.
pub(crate) fn has_bold_tracking(style: &TextStyle) -> bool {
    style.bold && style.metric_font_family.as_deref() == Some(HANYANG_HFT_METRIC_FACE)
}

pub(crate) fn uses_hanyang_bracket_ink_without_tracking(
    style: &TextStyle,
    latin: Option<&LatinSlotMetrics>,
    ch: char,
) -> bool {
    // 채점 기준 HWP5의 독립 한컴 2020·2024 Print에서 굵은 대괄호는
    // 윤곽에 획을 더하면서 자체 전진을 유지한다. 숫자는 같은 family라도
    // sample16의 날짜처럼 Type3 굵기 전진을 쓰므로 기존 계약을 유지한다.
    style.bold
        && !style.italic
        && !style.source_hwp3_hft_bold
        && matches!(ch, '[' | ']')
        && latin.map_or(style.metric_font_family.as_deref(), |slot| {
            slot.metric_font_family.as_deref()
        }) == Some(HANYANG_HFT_METRIC_FACE)
}

/// 한컴 2020의 HWPX 인쇄에서 한양신명조 HFT의 숫자와 구두점은 굴림 CID의 윤곽만 굵어지고
/// 보통 굵기의 전진을 쓴다. 같은 문단의 한글 Type3 전진과 실제 선택한 원본 프로그램은
/// 보존한다. 전진과 따옴표 잉크의 정렬이 같은 글자에 적용되도록 이 판정을 함께 소비한다.
pub(crate) fn uses_hanyang_fallback_ink(
    style: &TextStyle,
    latin: Option<&LatinSlotMetrics>,
    ch: char,
) -> bool {
    latin.map_or(style.hanyang_fallback_ink, |slot| slot.hanyang_fallback_ink)
        && style.bold
        && !style.italic
        && !style.natural_program_metrics
        && matches!(
            ch,
            '0'..='9' | '(' | ')' | ',' | '.' | ':' | '‘' | '’' | '∼' | '～' | '□'
        )
        && latin.map_or(style.metric_font_family.as_deref(), |slot| {
            slot.metric_font_family.as_deref()
        }) == Some(HANYANG_HFT_METRIC_FACE)
        && latin
            .map_or(style.selected_primary_font_program, |slot| {
                slot.selected_primary_font_program
            })
            .is_none()
}

/// 한양신명조 이름의 괘선 기호(U+2500–257F)는 HFT Type3 프로그램이 아니라 같은 이름의
/// CID TrueType 동반 글꼴이 그린다. 2009 교원능력평가 여론조사 머리말의 굵은 ═×44
/// (10pt·장평 101%·자간 −3%)를 한컴 2020 Print는 그 동반 글꼴(ToUnicode: 숫자·구두점·
/// ※·○·═)의 /W 1000 으로 찍고, 원점 간격은 13.01px 로 HFT 굵기 0.05em 전진이 없다.
/// 폭 표가 없을 때의 전각 폭과 굵기 전진 제외가 이 판정을 함께 소비한다. 다른 글꼴의
/// 괘선(같은 문서 응답자 특성표의 글자 괘선)은 기존 폭 경로를 유지한다. #8480 한컴 2022
/// Print에서 HFT Type3(T11)이 직접 그린 ┏├┗┬┕는 HFT 프로그램의 글자라 제외한다.
pub(crate) fn is_hanyang_companion_box_drawing(
    style: &TextStyle,
    latin: Option<&LatinSlotMetrics>,
    ch: char,
) -> bool {
    ('\u{2500}'..='\u{257F}').contains(&ch)
        && !matches!(ch, '┏' | '├' | '┗' | '┬' | '┕')
        && latin.map_or(style.metric_font_family.as_deref(), |slot| {
            slot.metric_font_family.as_deref()
        }) == Some(HANYANG_HFT_METRIC_FACE)
}

fn fixed_ascii_face(face: Option<&str>) -> bool {
    matches!(face, Some("고딕" | "명조" | "산세리프"))
}

pub(crate) fn has_fixed_ascii_bold_tracking(style: &TextStyle) -> bool {
    style.bold
        && !style.italic
        && (fixed_ascii_face(
            style
                .original_glyph_metric_family
                .as_deref()
                .map(String::as_str),
        ) || style.ascii_punct_latin.as_deref().is_some_and(|slot| {
            fixed_ascii_face(
                slot.original_glyph_metric_family
                    .as_deref()
                    .map(String::as_str),
            )
        }))
}

pub(crate) fn bold_advance(
    style: &TextStyle,
    ch: char,
    ordinary_advance: f64,
    em_advance: f64,
    original_glyph_face: Option<&str>,
) -> f64 {
    // 독립 ASCII95, 고딕/명조/산세리프의10/20pt Print에서 자연 폭은
    // 일반·굵게 모두0.5em이고 굵은 비공백 원점만 약0.05em 더 전진한다.
    // 실제 TTF 선택은 원본 부분 메트릭 이름이 없으므로 적용되지 않는다.
    if style.bold && !style.italic && fixed_ascii_face(original_glyph_face) && ch.is_ascii_graphic()
    {
        return em_advance * 0.05;
    }
    if has_bold_tracking(style) && !ch.is_whitespace() && !ch.is_control() {
        return em_advance * 0.05;
    }
    if style.bold
        && style.metric_font_family.as_deref() == Some(HUMAN_HFT_METRIC_FACE)
        && ('\u{AC00}'..='\u{D7A3}').contains(&ch)
    {
        ordinary_advance * 0.05
    } else {
        0.0
    }
}
