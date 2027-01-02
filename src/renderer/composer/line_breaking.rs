//! 줄 나눔 엔진 (Line Breaking Engine)
//!
//! 문단 텍스트를 토큰화하고 줄 나눔을 수행한다.
//! 한글 어절/글자, 영어 단어/하이픈, CJK 개별 분할을 지원한다.

use super::picture_anchor_projection::{self, FramePurpose};
use super::supplemental_clusters::{ParagraphMetricScope, SourceScalars};
use super::{char_lang_slot, find_active_char_shape, is_lang_neutral, ComposedParagraph};
use crate::model::control::{Control, CTRL_CHAR_CODE_UNITS};
use crate::model::paragraph::{CharShapeRef, ColumnBreakType, LineSeg, Paragraph, SpaceMetric};
use crate::model::style::{Alignment, HeadType, LineSpacingType};
use crate::renderer::equation_tac_flow::indent_leaves_line_room_hwp;
use crate::renderer::layout::{
    estimate_text_width, glyph_letter_spacing_advance, hancom_regenerated_space_width, is_cjk_char,
    kopub_space_advance_em, line_break_text_width, resolved_letter_spacing,
};
use crate::renderer::layout_frame::{FrameRowMetrics, LayoutFrame, ParagraphBox, RowSegment};
use crate::renderer::style_resolver::storage::{Storage, Unbounded};
use crate::renderer::style_resolver::{
    detect_lang_category, is_latin_slot_symbol, ResolvedParaStyle, ResolvedStyleSet,
};
use crate::renderer::{hwpunit_to_px, px_to_hwpunit};
use std::ops::Range;

mod inline_frame_input;
mod list_marker_metrics;
mod stored_external_geometry;
use stored_external_geometry::stored_rows_require_external_geometry;

struct PreparedParagraphKerning {
    context: std::sync::Arc<crate::renderer::kerning::KerningMeasurementContext>,
    scalar_styles: Vec<crate::renderer::kerning::KerningParagraphScalarStyle>,
    hard_boundaries: Vec<bool>,
    measurement: std::sync::Arc<crate::renderer::kerning::KerningParagraphMeasurement>,
}

struct PreparedParagraphProjection {
    base_positions: Vec<f64>,
    kerning_scalar_styles: Vec<crate::renderer::kerning::KerningParagraphScalarStyle>,
    shaping_scalar_styles:
        Vec<crate::renderer::shaping_paragraph::HorizontalShapingParagraphScalarStyle>,
    hard_boundaries: Vec<bool>,
}

/// A complete, source-independent projection of one supported Picture wrap
/// band. The document layer owns the one-shot publication of every paragraph
/// in this range.
#[derive(Debug, Clone)]
pub(crate) struct PictureBandLayout {
    pub(crate) paragraph_range: Range<usize>,
    pub(crate) line_segs: Vec<Vec<LineSeg>>,
    pub(crate) space_metrics: Vec<Vec<(u32, SpaceMetric)>>,
    pub(crate) preserved_stored: Vec<bool>,
}

/// How the frame resolved a paragraph's stored rows.
///
/// Stored rows are a cache of a prior frame computation. Reuse is therefore
/// allowed only after the current frame reproduces their physical-row key:
/// interval count plus exact `column_start`/`segment_width` for every slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StoredRowResolution {
    /// The current frame admitted every stored physical row exactly.
    ///
    /// This is the right answer rather than a placeholder, and the reason is
    /// worth stating because "the frame owns both routes" makes it sound wrong.
    /// The frame is licensed to write two lanes, and on this arm neither one
    /// has anything to say:
    ///
    /// - **Geometry** (`column_start`, `segment_width`). Publishing is a no-op
    ///   by construction: exact equality is the admission test.
    /// - **Row metrics** (`line_height`, `baseline_distance`, `line_spacing`).
    ///   Deliberately not published: §1.4.1's accept-arm write-back is not
    ///   implemented. [`LayoutFrame::try_admit_stored_rows`] records the
    ///   measurement that settled it — publishing them took the suite from
    ///   5983 passed / 2 failed to 5979 / 6.
    ///
    /// So the stored partition may stand only after the frame has checked it.
    Stored,
    /// The stored rows were stale or their physical-row key did not match the
    /// current frame, so strict reflow carved replacement rows. The rows live in
    /// the frame; take them with `project_line_segs()`.
    Reflowed,
}

/// What a caller may conclude from an exact stored-row geometry miss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StoredRowMissPolicy {
    /// The caller knows its Frame inputs are current and may publish fresh rows.
    Reflow,
    /// Imported geometry is not derivable from this Frame. A dirty text/style
    /// partition still reflows; a clean geometry miss stays with its source owner.
    UnmodelledUnlessStale,
}

/// 줄 나눔 토큰
#[derive(Debug, Clone)]
pub(crate) enum BreakToken {
    /// 제어 soft-hyphen은 중간 전진 없이, 하이픈이 fit하는 줄 끝만 제공한다.
    DiscretionaryHyphen {
        idx: usize,
        width: f64,
        max_font_size: f64,
    },
    /// 분할 불가 텍스트 조각 (어절/단어/글자)
    /// char_widths: 글자별 px 폭 (char_level_break용, 단일 글자 토큰은 비어있음)
    Text {
        start_idx: usize,
        end_idx: usize,
        /// K0 scalar pen width. Dynamic space/tab accounting and boundary
        /// pair correction are applied against this invariant base.
        base_width: f64,
        /// Owned paragraph-position token total. K0에서는 base_width와 같다.
        width: f64,
        max_font_size: f64,
        base_char_widths: Vec<f64>,
        char_widths: Vec<f64>,
    },
    /// 공백 (줄 바꿈 가능 지점, 줄 끝에서 흡수)
    Space {
        idx: usize,
        width: f64,
        /// [#7418] 자간을 적용하기 **전**의 공백 폭(px). 공백 최소값(condense)은 이 폭의
        /// c% 만큼 줄인다 — 한/글 2024 합성 실험(자간 −20·−12·−6·+10% × condense 0~75,
        /// 777줄)에서 자간 적용 후 폭을 기준으로 하면 음수 자간 문단이 한 줄에 덜 담았다.
        condense_base: f64,
        max_font_size: f64,
        /// 이 자리에 함께 놓인 글자처럼 취급 개체의 폭(px, 없으면 0). `width` 에 들어 있다.
        /// 개체는 줄 끝에 걸 수 없지만 그 뒤 공백은 다른 공백처럼 줄 끝에 건다.
        inline_width: f64,
    },
    /// 탭 (줄 바꿈 가능 지점, 폭은 줄 위치에 따라 동적)
    Tab {
        idx: usize,
        max_font_size: f64,
        auto_left_target: Option<f64>,
    },
    /// 강제 줄 바꿈 (\n)
    LineBreak { idx: usize },
}

/// 글자처럼 취급되는 인라인 제어문의 문단 내 위치와 물리 크기.
///
/// HWP `PARA_TEXT`에는 수식·그림 본문이 보이지 않는 8 UTF-16 단위 제어문자로
/// 들어가므로, visible text만 토큰화하면 제어문이 차지한 폭이 사라진다. 재조판은
/// 그 폭과 높이를 별도로 들고 줄나눔과 line box에 반영해야 한다 (#3211).
#[derive(Debug, Clone, Copy)]
struct FlowInlineControl {
    char_position: usize,
    utf16_position: u32,
    width_hwp: i32,
    height_hwp: i32,
    /// Equation supplies an object-owned baseline for the physical row. Other
    /// inline objects keep the text metrics already selected by the caller.
    baseline_distance_hwp: Option<i32>,
    /// Source-owned participation in paragraph line spacing is separate from
    /// the object's occupied height. A larger non-participant must not enlarge it.
    spacing_height_hwp: Option<i32>,
}

impl FlowInlineControl {
    /// 이 개체가 기준선 위로 차지하는 거리. 수식·덧말은 제 기준선을, 그 밖의 개체는 높이의 비율을 쓴다.
    fn ascent_hwp(&self) -> i32 {
        self.baseline_distance_hwp
            .unwrap_or_else(|| baseline_distance_hwp(self.height_hwp))
    }
}

/// 줄 채움 결과
#[derive(Debug, Clone, PartialEq)]
struct LineBreakResult {
    start_idx: usize,
    end_idx: usize, // exclusive
    max_font_size: f64,
    has_line_break: bool, // 강제 줄 바꿈 여부
}

/// Why one carved interval stopped receiving text.
///
/// A false `has_line_break` alone is ambiguous: a segment can stop because it
/// reached its interval, or because it finished the paragraph. Frame layout
/// needs the distinction to decide whether the next horizontal interval is
/// part of the same physical row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FillTermination {
    IntervalFull,
    ForcedBreak,
    ParagraphEnd,
}

#[derive(Debug, Clone, PartialEq)]
struct FilledInterval {
    line: LineBreakResult,
    termination: FillTermination,
}

/// 줄 머리 금칙: 줄 시작에 올 수 없는 문자
pub(crate) fn is_line_start_forbidden(ch: char) -> bool {
    matches!(
        ch,
        ')' | ']'
            | '}'
            | ','
            | '.'
            | '!'
            | '?'
            | ';'
            | ':'
            | '\''
            | '"'
            | '\u{3001}'
            | '\u{3002}'
            | '\u{2026}'
            // ONE DOT LEADER도 앞 글자와 줄을 함께 소유한다. UAX #14 IN/LB22와
            // 독립 한컴 Print의 `흡|기․냉각수`처럼 점만 다음 줄 머리로 보내지 않는다.
            | '\u{2024}'
            | '\u{00B7}'
            // ‧ HYPHENATION POINT — 한컴 저장 조판 실측: 줄머리 0건 · 줄끝 2건.
            // `·`(U+00B7)는 이미 있는데 이것만 빠져 있어 줄 머리로 내려갔다.
            | '\u{2027}'
            | '\u{2015}'
            | '\u{30FC}'
            | '\u{300B}'
            | '\u{300D}'
            | '\u{300F}'
            | '\u{3011}'
            | '\u{FF09}'
            | '\u{FF5D}'
            | '\u{3015}'
            | '\u{3009}'
            | '\u{FF1E}'
            | '\u{226B}'
            | '\u{FF3D}'
            | '\u{FE5E}'
            | '\u{301E}'
            | '\u{2019}'
            | '\u{201D}'
            | '\u{FF0C}'
            | '\u{FF0E}'
            | '\u{FF01}'
            | '\u{FF1F}'
            | '\u{FF1B}'
            | '\u{FF1A}'
            | '%'
            | '\u{2030}'
            | '\u{2103}'
            | '\u{00B0}'
            | '\u{FF05}'
    )
}

/// 줄 꼬리 금칙: 줄 끝에 올 수 없는 문자
/// [#7418] 글자 단위 한글 문단에서 `start_idx` 의 한글 글자 **앞**이 줄 끝 자리인가.
///
/// 글자 단위 모드는 한글 글자마다 그 **뒤**를 줄 끝 후보로 등록한다. 그래서 한글 앞에
/// 라틴·숫자 토큰이 공백 없이 붙으면(`3,588만원`) 그 경계를 끊을 수 없었고, `만` 이 넘치면
/// 줄이 앞 공백으로 되감겨 `3,588` 까지 다음 줄로 내려갔다. 한/글은 그 경계에서 끊는다 —
/// 말뭉치 `pdf/` 에서 같은 문단의 이어진 줄이 라틴·숫자로 끝나고 한글로 시작하는 경계가
/// 809곳이다(`제37조제1|항` · `CBTA|훈련체계` · `Annex 1|의` · `연간 10|시간`).
///
/// 직전 글자가 공백이면 이미 공백 토큰이 줄 끝 후보이고, 줄 끝 금칙 문자(`(`·`「` 등)면
/// 줄 끝에 둘 수 없다. 직전이 한글이면 그 글자 뒤로 이미 등록된 같은 자리다.
fn break_before_text_token(
    text_chars: &[char],
    start_idx: usize,
    line_start_idx: usize,
    korean_break_unit: u8,
) -> bool {
    if start_idx <= line_start_idx || start_idx >= text_chars.len() {
        return false;
    }
    let previous = text_chars[start_idx - 1];
    // 독립 한컴 Print는 같은 폭의 연속 하이픈을 번호 뒤에도 채운다.
    // 이미 분리된 두 하이픈 토큰 사이에 후보를 두어 앞 공백까지 되감지 않는다.
    if previous == '-' && text_chars[start_idx] == '-' {
        return true;
    }
    // UAX #14의 CB(OBJECT REPLACEMENT CHARACTER, LB20)는 개체 앞의
    // 줄바꿈 기회를 갖는다. 이 경계를 빠뜨리면 넓은 인라인 표 앞의
    // 이모지·라틴 글자까지 이전 공백으로 되감겨 빈 줄이 하나 더 생긴다.
    // 여는 금칙 문자와 명시적인 줄바꿈 억제 문자는 기존 결합을 유지한다.
    if text_chars[start_idx] == '\u{FFFC}'
        && !previous.is_whitespace()
        && !is_line_end_forbidden(previous)
        && !matches!(previous, '\u{2060}' | '\u{FEFF}')
    {
        return true;
    }
    // 개체 뒤도 같은 LB20의 줄바꿈 기회다. 영문·숫자 낱말은 개체 옆에 다 들지 않으면
    // 통째로 다음 줄로 간다(한글 2024 인쇄, 본문 폭 93% 표와 도형). 이 후보가 없으면 낱말이
    // 글자 단위로 끊긴다. 한글 낱말은 한/글도 개체 옆에서 글자 단위로 끊으므로 넣지 않는다.
    if previous == '\u{FFFC}'
        && (is_latin(text_chars[start_idx]) || text_chars[start_idx].is_ascii_digit())
    {
        return true;
    }
    // 수식 뒤 단위의 곱셈점도 낱말 경계다. 독립 Print의 `(kN․|m)`처럼
    // 앞쪽 단위가 물리 폭 안에 들면 공백/수식 앞까지 되감지 않는다.
    if matches!(previous, '\u{2024}' | '\u{2219}')
        && !is_line_start_forbidden(text_chars[start_idx])
    {
        return true;
    }
    // 독립 한컴 Print의 `<개정 ...>`은 여는 꺾쇠와 다음 글자가 한 줄을
    // 소유한다. 단독 `<`는 비교·리다이렉션 연산자로 줄 끝에 올 수 있으므로
    // 뒤에 공백 없이 이어지는 짝 닫힘이 확인된 경우에만 이 계약을 쓴다.
    let paired_angle_open = previous == '<'
        && text_chars
            .get(start_idx)
            .is_some_and(|c| !c.is_whitespace())
        && text_chars[start_idx..]
            .iter()
            .take_while(|c| !matches!(**c, '\n' | '\r' | '<'))
            .any(|c| *c == '>');
    // [#2185] bit7=1 = 글자 단위
    korean_break_unit == 1
        && start_idx > line_start_idx
        && text_chars.get(start_idx).is_some_and(|c| is_hangul(*c))
        && text_chars.get(start_idx - 1).is_some_and(|prev| {
            !prev.is_whitespace() && !paired_angle_open && !is_line_end_forbidden(*prev)
        })
}

/// 글자 단위 문단에서 기호 슬롯 글자(`detect_lang_category` 5)와 공백 없이 맞닿은 경계.
///
/// 한글 줄 나눔이 글자 단위이면 기호 글자는 한글 글자처럼 그 앞뒤가 줄 경계 후보다.
/// 영문 줄 나눔(낱말)은 라틴 낱말 안에만 적용되고, 낱말에 공백 없이 붙은 기호와의 경계는
/// 끊을 수 있다. 원본 저장 줄(성북구 자원순환집행계획 구역 0 문단 292
/// `동경 126°97'|∼127°07'`)과 `samples/` 글자 단위 문단의 저장 줄 경계(라틴|기호 19곳
/// `300,000|–360,000`·`1.6|㎧`, 기호|라틴 22곳 `3개월∼|1년`·`6:1～|7:1`)가 같은 규칙이다.
/// 어절 단위 문단은 2곳뿐이라 종전대로 묶고, 줄머리·줄끝 금칙도 종전대로 지킨다.
///
/// 이 후보도 다른 줄 끝 후보와 같이 문단의 공백 최소값 예산 안에서 줄에 든다. 같은 문단의
/// 한/글 Print 1행은 공백을 5.52pt에서 5.28pt로 줄여 `'`까지 담고, 예산을 넘어야 들어갈
/// `∼`는 다음 줄로 보낸다.
fn symbol_boundary_break(
    text_chars: &[char],
    start_idx: usize,
    line_start_idx: usize,
    korean_break_unit: u8,
) -> bool {
    if korean_break_unit != 1 || start_idx <= line_start_idx || start_idx >= text_chars.len() {
        return false;
    }
    let previous = text_chars[start_idx - 1];
    let current = text_chars[start_idx];
    (detect_lang_category(current) == 5 || detect_lang_category(previous) == 5)
        && !previous.is_whitespace()
        && !current.is_whitespace()
        && !is_line_end_forbidden(previous)
        && !is_line_start_forbidden(current)
        && !matches!(previous, '\u{2060}' | '\u{FEFF}')
}

/// 독립 Print에서 낱말 유지 문단도 한점 리더·분철점 뒤에서 나뉜다.
/// 같은 폭의 U+00B7·ASCII 마침표는 라틴 낱말을 유지한다. 글꼴 슬롯과
/// 줄 경계는 별도 계약이며, 이미 분리한 기호 토큰의 끝을 공통 소비한다.
pub(crate) fn can_break_after_text_token(token: &[char], korean_break_unit: u8) -> bool {
    let Some((&ch, tail)) = token.split_first() else {
        return false;
    };
    // 글자 단위의 줄 끝은 그 글자에 붙은 줄머리 금칙 문자까지 함께 소비한다.
    if !tail.iter().all(|ch| is_line_start_forbidden(*ch)) {
        return false;
    }
    if is_hangul(ch) || ch.is_ascii_digit() {
        korean_break_unit == 1
    } else {
        // CJK 호환 단위도 한자로 된 낱글자처럼 줄 끝 후보를 소유한다.
        // Unicode Line_Break의 3300..33FF는 모두 ID다. 독립 한컴 Print의
        // `0.5㎥|/kg`에서 단위 뒤 후보를 잃고 앞 공백까지 되감지 않는다.
        // 원문 슬롯·전진폭과 후행 문자의 기존 금칙 판정은 바꾸지 않는다.
        is_cjk_ideograph(ch) || matches!(ch, '\u{3300}'..='\u{33FF}' | '\u{2024}' | '\u{2027}')
    }
}

pub(crate) fn is_line_end_forbidden(ch: char) -> bool {
    // ASCII 작은/큰따옴표는 여는/닫는 모양이 같아 문자값만으로 줄끝 금칙으로
    // 분류할 수 없다. 독립2020 Print의 공백 뒤 여는 ASCII 따옴표도 줄끝에
    // 남고, 다음 한글은 다음 줄로 간다. A' 같은 기존 닫는 prime 경계도 유지한다.
    // 방향이 명시된 여는 따옴표·괄호와 기존 줄머리 금칙은 별도로 유지한다.
    matches!(
        ch,
        '(' | '['
            | '{'
            | '\u{300A}'
            | '\u{300C}'
            | '\u{300E}'
            | '\u{3010}'
            | '\u{FF08}'
            | '\u{FF5B}'
            | '\u{3014}'
            | '\u{3008}'
            | '\u{FF1C}'
            | '\u{226A}'
            | '\u{FF3B}'
            | '\u{301D}'
            | '\u{2018}'
            | '\u{201C}'
            | '$'
            | '\u{20A9}'
            | '\u{00A3}'
            | '\u{20AC}'
            | '\u{00A5}'
            | '\u{FF04}'
            | '\u{FFE5}'
    )
}

/// HWP 5 문단 모양 속성 2의 bit 4(영문), bit 5(숫자).
/// 한컴 Print의 ‘제0712호’, ‘비타민 A와’는 경계마다 한글 전각의
/// 1/4만큼 전진한다. 공백이나 구두점이 끼면 직접 맞닿은 쌍이 아니다.
impl ResolvedParaStyle {
    pub(crate) fn automatic_gap(
        &self,
        a: char,
        b: char,
        offsets: &[u32],
        right: usize,
        hangul_size: impl FnOnce(bool) -> f64,
    ) -> f64 {
        // 보이는 글자 사이에 본문 제어 문자가 있으면 같은 경계가 아니다.
        if right == 0
            || offsets
                .get(right - 1)
                .zip(offsets.get(right))
                .is_some_and(|(&prev, &next)| prev.checked_add(1) != Some(next))
        {
            return 0.0;
        }
        let enabled = |c: char| {
            (self.auto_space_kr_en && c.is_ascii_alphabetic())
                || (self.auto_space_kr_num && c.is_ascii_digit())
        };
        if enabled(b) && is_hangul(a) && a != 'ㆍ' {
            hangul_size(true) / 4.0
        } else if enabled(a) && is_hangul(b) && b != 'ㆍ' {
            hangul_size(false) / 4.0
        } else {
            0.0
        }
    }
}

/// 원문 문자 경계별 전진폭. 새 줄 첫 토큰은 앞 글자와 분리됐으므로 제외한다.
fn paragraph_gaps<S: Storage>(
    para: &Paragraph,
    chars: &[char],
    styles: &ResolvedStyleSet,
    storage: &S,
) -> Result<Vec<i32>, S::Error> {
    let Some(style) = styles
        .para_styles
        .get(para.para_shape_id as usize)
        .filter(|s| s.auto_space_kr_en || s.auto_space_kr_num)
    else {
        return Ok(Vec::new());
    };
    let mut gaps = Vec::new();
    for (idx, pair) in chars.windows(2).enumerate() {
        let gap = style.automatic_gap(pair[0], pair[1], &para.char_offsets, idx + 1, |left| {
            let pos = if left { idx } else { idx + 1 };
            let offset = para.char_offsets.get(pos).copied().unwrap_or(pos as u32);
            token_line_font_size(styles, find_active_char_shape(&para.char_shapes, offset))
        });
        if gap > 0.0 {
            if gaps.is_empty() {
                gaps = storage.vec(chars.len())?;
                gaps.resize(chars.len(), 0);
            }
            gaps[idx + 1] = to_hwp(gap);
        }
    }
    Ok(gaps)
}

fn leading_gap(gaps: &[i32], start: usize, line_start: usize) -> i32 {
    if start > line_start {
        gaps.get(start).copied().unwrap_or(0)
    } else {
        0
    }
}

/// 한글 음절/자모 여부 (옛한글 확장 자모 포함)
fn is_hangul(ch: char) -> bool {
    ('\u{AC00}'..='\u{D7A3}').contains(&ch)       // 한글 음절
        || ('\u{1100}'..='\u{11FF}').contains(&ch) // 한글 자모
        || ('\u{3130}'..='\u{318F}').contains(&ch) // 한글 호환 자모 (ㆍ U+318D 포함)
        || ('\u{A960}'..='\u{A97F}').contains(&ch) // 한글 자모 확장-A (옛한글 초성)
        || ('\u{D7B0}'..='\u{D7FF}').contains(&ch) // 한글 자모 확장-B (옛한글 중/종성)
}

/// 라틴 문자 여부 (영문+숫자)
/// 영문 낱말을 이루는 글자. 영문 슬롯 기호(`·`·`°`·곡선 따옴표)는 글꼴만 영문
/// 슬롯이고 낱말 글자가 아니다(#7702).
fn is_latin(ch: char) -> bool {
    detect_lang_category(ch) == 1 && !is_latin_slot_symbol(ch)
}

/// 영문 낱말 안에 머무는 글자 — 언어 중립 문자와, 중립 문자이던 Latin-1 기호(U+00A1–00BF,
/// `·`·`°` 포함 — #7702·#8136). 글꼴만 영문 슬롯으로 옮겼고 낱말 경계는 바꾸지 않는다.
/// 곡선·아래 따옴표는 종전처럼 낱말을 끊는다.
fn stays_in_latin_word(ch: char) -> bool {
    is_lang_neutral(ch) || matches!(ch, '\u{00A1}'..='\u{00BF}')
}

/// 한글 글자 단위 조판에서 비라틴 줄머리 금칙 앞의 숫자는 영문 낱말이 아니다.
/// 독립 한컴 Print는 `140℃`를 `14|0℃`로 나누지만 `140%`와 `ABC℃`는
/// 낱말째 이월한다. 마지막 숫자와 금칙 문자는 기존 글자 토큰의 흡수 규칙이
/// 함께 소유한다. 글꼴 슬롯이나 숫자의 실제 전진폭은 바꾸지 않는다.
fn numeric_run_before_non_latin_closer(chars: &[char], start: usize) -> Option<usize> {
    let end = start
        + chars[start..]
            .iter()
            .take_while(|ch| ch.is_ascii_digit())
            .count();
    chars
        .get(end)
        .filter(|ch| is_line_start_forbidden(**ch) && !is_latin(**ch) && !stays_in_latin_word(**ch))
        .map(|_| end)
}

/// CJK 문자 여부 (한자/일본어 — 개별 분할 대상)
fn is_cjk_ideograph(ch: char) -> bool {
    let lang = detect_lang_category(ch);
    lang == 2 || lang == 3 // Chinese or Japanese
}

/// 문단 텍스트를 줄 나눔 토큰으로 분할한다.
pub(crate) fn tokenize_paragraph(
    text_chars: &[char],
    char_offsets: &[u32],
    char_shapes: &[CharShapeRef],
    styles: &ResolvedStyleSet,
    english_break_unit: u8,
    korean_break_unit: u8,
) -> Vec<BreakToken> {
    tokenize_paragraph_with_regenerated_space_metric(
        text_chars,
        char_offsets,
        char_shapes,
        styles,
        english_break_unit,
        korean_break_unit,
        SpaceMetric::Stored,
        &[],
        false,
        SourceScalars::default(),
    )
}

impl SpaceMetric {
    /// 줄 채움과 실제 run 배치가 소비하는 동일한 공백 규칙.
    pub(crate) fn apply_to_style(self, style: &mut crate::renderer::TextStyle) {
        match self {
            Self::Stored => {}
            Self::HancomRegenerated => {
                if hancom_regenerated_space_width(style).is_some() {
                    style.layout_half_space = true;
                }
            }
            Self::HalfCell => {
                style.layout_half_space = true;
            }
            Self::KoPubJustified => {
                if let Some(em) = kopub_space_advance_em(style) {
                    style.font_space_em = Some(em);
                }
            }
            Self::Word { latin, reduced } => {
                let program_space = || {
                    crate::renderer::style_resolver::declared_space_advance_em(
                        &style.font_family,
                        style.bold,
                        style.italic,
                    )
                };
                let em = style
                    .font_space_em
                    .or_else(|| latin.then(program_space).flatten())
                    .or(style.layout_half_space_em)
                    .unwrap_or(0.5);
                // 같은 원문의 한컴 2020·2024 Print에서 네 글꼴의 반각과
                // 글꼴 hmtx 전진을 대조하면 2024 조정은 양쪽 모두 원래 폭의 70%다.
                style.font_space_em = Some(if reduced { em * 0.7 } else { em });
            }
        }
    }

    fn space_advance(self, style: &crate::renderer::TextStyle) -> f64 {
        let mut selected = style.clone();
        self.apply_to_style(&mut selected);
        line_break_text_width(" ", &selected)
    }
}

/// `space_metric` 은 공백 advance 규칙이다. 일반 HWP/HWPX tokenization 은 저장
/// `LINE_SEG` 호환성을 위해 [`SpaceMetric::Stored`] 를 쓴다.
/// 상대 크기는 글리프 폭과 표시 크기이며 기본 줄 상자를 바꾸지 않는다.
/// 원본 LineSeg도 상대 크기 95%(줄이기)·106%(키우기, #7398 `exam_eng.hwp`
/// 라틴 문단 `lh = th = 1150`) 모두 기준 크기의 textheight를 보존한다.
fn token_line_font_size(styles: &ResolvedStyleSet, style_id: u32) -> f64 {
    styles
        .char_styles
        .get(style_id as usize)
        .map(|s| s.font_size)
        .filter(|size| *size > 0.0)
        .unwrap_or(12.0)
}

/// Lexical text units shared with physical TAC row placement. Inline control
/// boundaries remain owned by the caller, rather than joined into a word.
pub(crate) fn text_word_ranges(para: &Paragraph, styles: &ResolvedStyleSet) -> Vec<Range<usize>> {
    match text_word_ranges_with_storage(para, styles, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn text_word_ranges_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    storage: &S,
) -> Result<Vec<Range<usize>>, S::Error> {
    let chars: Vec<_> = storage.collect(styles.body_chars(&para.text))?;
    let style = styles.para_styles.get(para.para_shape_id as usize);
    storage.collect(
        try_tokenize_paragraph_with_regenerated_space_metric(
            &chars,
            &para.char_offsets,
            &para.char_shapes,
            styles,
            style.map_or(0, |s| s.english_break_unit),
            style.map_or(0, |s| s.korean_break_unit),
            SpaceMetric::Stored,
            &[],
            para.control_mask & (1 << 0x18) != 0,
            SourceScalars::of(para),
            storage,
        )?
        .into_iter()
        .filter_map(|token| match token {
            BreakToken::Text {
                start_idx, end_idx, ..
            } => Some(start_idx..end_idx),
            _ => None,
        }),
    )
}

fn tokenize_paragraph_with_regenerated_space_metric(
    text_chars: &[char],
    char_offsets: &[u32],
    char_shapes: &[CharShapeRef],
    styles: &ResolvedStyleSet,
    english_break_unit: u8,
    korean_break_unit: u8,
    space_metric: SpaceMetric,
    inline_controls: &[FlowInlineControl],
    soft_hyphen_control: bool,
    source_scalars: SourceScalars<'_>,
) -> Vec<BreakToken> {
    match try_tokenize_paragraph_with_regenerated_space_metric(
        text_chars,
        char_offsets,
        char_shapes,
        styles,
        english_break_unit,
        korean_break_unit,
        space_metric,
        inline_controls,
        soft_hyphen_control,
        source_scalars,
        &crate::renderer::style_resolver::storage::Unbounded,
    ) {
        Ok(tokens) => tokens,
        Err(never) => match never {},
    }
}

fn try_tokenize_paragraph_with_regenerated_space_metric<
    S: crate::renderer::style_resolver::storage::Storage,
>(
    text_chars: &[char],
    char_offsets: &[u32],
    char_shapes: &[CharShapeRef],
    styles: &ResolvedStyleSet,
    english_break_unit: u8,
    korean_break_unit: u8,
    space_metric: SpaceMetric,
    inline_controls: &[FlowInlineControl],
    soft_hyphen_control: bool,
    source_scalars: SourceScalars<'_>,
    storage: &S,
) -> Result<Vec<BreakToken>, S::Error> {
    let text_len = text_chars.len();
    if text_len == 0 {
        return Ok(Vec::new());
    }

    let mut tokens = Vec::new();
    let mut i = 0;
    let metric_scope = ParagraphMetricScope::try_new(text_chars, styles, storage)?
        .with_space_metric(space_metric)
        .with_source_scalars(source_scalars);
    let mut current_lang: usize = 0;
    // 같은 숫자열의 끝은 한 번만 찾는다. 긴 숫자열을 글자마다 재탐색하지 않는다.
    let mut numeric_closer_end = 0;

    while i < text_len {
        storage.reserve(&mut tokens, 1)?;
        let ch = text_chars[i];

        if soft_hyphen_control && ch == '\u{00AD}' {
            let position = char_offsets.get(i).copied().unwrap_or(i as u32);
            let shape = find_active_char_shape(char_shapes, position);
            let style = metric_scope.try_style(styles, shape, current_lang, i, storage)?;
            storage.push(
                &mut tokens,
                BreakToken::DiscretionaryHyphen {
                    idx: i,
                    width: line_break_text_width("-", &style),
                    max_font_size: token_line_font_size(styles, shape),
                },
            )?;
            i += 1;
            continue;
        }

        // 강제 줄 바꿈
        if ch == '\n' {
            storage.push(&mut tokens, BreakToken::LineBreak { idx: i })?;
            i += 1;
            continue;
        }

        // 탭
        if ch == '\t' {
            let utf16_pos = if i < char_offsets.len() {
                char_offsets[i]
            } else {
                i as u32
            };
            let style_id = find_active_char_shape(char_shapes, utf16_pos);
            let ts = metric_scope.try_style(styles, style_id, current_lang, i, storage)?;
            let font_size = token_line_font_size(styles, style_id);
            storage.push(
                &mut tokens,
                BreakToken::Tab {
                    idx: i,
                    max_font_size: font_size,
                    auto_left_target: None,
                },
            )?;
            i += 1;
            continue;
        }

        // 공백 (줄 바꿈 지점) — NonBreakingSpace(\u{00A0})는 제외
        // 개체 슬롯은 뒤 글자와 별개의 분할 불가 토큰이다. 글꼴 글리프의
        // 폭은 없으며 공통 측정 결과가 제공한 물리 폭만 소비한다.
        if ch == '\u{FFFC}'
            && inline_controls
                .iter()
                .any(|control| control.char_position == i)
        {
            let width = inline_width_px_at(inline_controls, i, styles);
            let style_id = find_active_char_shape(
                char_shapes,
                char_offsets.get(i).copied().unwrap_or(i as u32),
            );
            storage.push(
                &mut tokens,
                BreakToken::Text {
                    start_idx: i,
                    end_idx: i + 1,
                    base_width: width,
                    width,
                    max_font_size: token_line_font_size(styles, style_id),
                    base_char_widths: storage.collect([width])?,
                    char_widths: storage.collect([width])?,
                },
            )?;
            i += 1;
            continue;
        }
        if ch == ' ' {
            let utf16_pos = if i < char_offsets.len() {
                char_offsets[i]
            } else {
                i as u32
            };
            let style_id = find_active_char_shape(char_shapes, utf16_pos);
            let ts = metric_scope.try_style(styles, style_id, current_lang, i, storage)?;
            let font_size = token_line_font_size(styles, style_id);
            let inline_width = inline_width_px_at(inline_controls, i, styles);
            let unspaced = crate::renderer::TextStyle {
                letter_spacing: 0.0,
                ..ts.clone()
            };
            storage.push(
                &mut tokens,
                BreakToken::Space {
                    idx: i,
                    width: space_metric.space_advance(&ts) + inline_width,
                    condense_base: space_metric.space_advance(&unspaced),
                    max_font_size: font_size,
                    inline_width,
                },
            )?;
            i += 1;
            continue;
        }

        // 한글 어절 또는 글자.
        // [#2185] bit7=1(KEEP_WORD)이 **글자 단위**, bit7=0(BREAK_WORD)이
        // 어절 단위 — 스키마 명목과 반대 (한컴 통제 실측 3중 확증: #2169
        // kbu 사다리, 80168 r10, #2185 giant-cell LINE_SEG [0,44,84,122]
        // 보존 대조). 종전 == 1 어절 분기는 역해석 (0da18bbc 회귀).
        if korean_break_unit == 1 && ch.is_ascii_digit() && i >= numeric_closer_end {
            numeric_closer_end = numeric_run_before_non_latin_closer(text_chars, i).unwrap_or(i);
        }
        let numeric_closer =
            korean_break_unit == 1 && ch.is_ascii_digit() && i < numeric_closer_end;
        if is_hangul(ch) || is_cjk_ideograph(ch) || numeric_closer {
            if korean_break_unit == 0 && is_hangul(ch) {
                // 어절 모드: 연속 한글 + 후행 금칙 문자를 하나의 토큰으로
                let start = i;
                let mut max_fs = 0.0f64;
                let mut token_lang = current_lang;

                while i < text_len {
                    let c = text_chars[i];
                    if soft_hyphen_control && c == '\u{00AD}' {
                        break;
                    }
                    if c == ' ' || c == '\n' || c == '\t' || c == '\u{FFFC}' {
                        break;
                    }
                    // 한글이 아니고 라틴이면 다른 토큰으로 분리
                    if !is_hangul(c) && is_latin(c) {
                        break;
                    }
                    // CJK 한자/일본어는 개별 토큰
                    if is_cjk_ideograph(c) {
                        break;
                    }

                    let utf16_pos = if i < char_offsets.len() {
                        char_offsets[i]
                    } else {
                        i as u32
                    };
                    let style_id = find_active_char_shape(char_shapes, utf16_pos);
                    let lang = if is_lang_neutral(c) {
                        token_lang
                    } else {
                        let detected = detect_lang_category(c);
                        token_lang = detected;
                        current_lang = detected;
                        detected
                    };
                    let ts = metric_scope.try_style(styles, style_id, lang, i, storage)?;
                    let fs = token_line_font_size(styles, style_id);
                    if fs > max_fs {
                        max_fs = fs;
                    }
                    i += 1;
                }

                // 후행 금칙 문자 (줄 머리 금칙) 흡수
                while i < text_len
                    && is_line_start_forbidden(text_chars[i])
                    && text_chars[i] != '\n'
                    && text_chars[i] != '\t'
                {
                    let c = text_chars[i];
                    let utf16_pos = if i < char_offsets.len() {
                        char_offsets[i]
                    } else {
                        i as u32
                    };
                    let style_id = find_active_char_shape(char_shapes, utf16_pos);
                    let lang = if is_lang_neutral(c) {
                        current_lang
                    } else {
                        let detected = detect_lang_category(c);
                        current_lang = detected;
                        detected
                    };
                    let ts = metric_scope.try_style(styles, style_id, lang, i, storage)?;
                    let fs = token_line_font_size(styles, style_id);
                    if fs > max_fs {
                        max_fs = fs;
                    }
                    i += 1;
                }

                if i > start {
                    // 토큰 폭과 **그 합을 이루는 글자별 폭**을 한 번에 받는다.
                    //
                    // 종전에는 글자별 폭을 inline control 이 있는 토큰에만 채웠다.
                    // 그러면 한 줄에 안 들어가는 보통의 한글 토큰이 글자 단위 폴백으로
                    // 내려갔을 때 `base_char_widths` 가 비어, 폴백이 측정과 무관한 상수
                    // (`line_max_fs.max(12.0)`) 로 글자를 잘랐다 — 같은 토큰을 재는 자가
                    // 둘이 된다. `#7407` 대상 셀(연속 줄 38208 HWPUNIT, 9pt 장평 95%)에서
                    // 실제 전진폭은 11.400px 인데 폴백은 12.000px 로 세어 줄마다 42자만
                    // 담았다 — 43번째 글자는 19px 을 남기고 들어가는데도 거부됐다.
                    // 한/글 출력은 같은 줄에 44자를 담는다.
                    let (width, char_widths) = try_measure_token_chars(
                        &metric_scope,
                        &text_chars[start..i],
                        start,
                        char_offsets,
                        char_shapes,
                        styles,
                        current_lang,
                        inline_controls,
                        true,
                        storage,
                    )?;
                    storage.push(
                        &mut tokens,
                        BreakToken::Text {
                            start_idx: start,
                            end_idx: i,
                            base_width: width,
                            width,
                            max_font_size: max_fs,
                            base_char_widths: storage.copy_slice(&char_widths)?,
                            char_widths,
                        },
                    )?;
                }
                continue;
            } else {
                // 글자 모드: 한글·CJK의 한 글자와 뒤따르는 줄머리 금칙을 함께 소유한다.
                // CJK도 독립 Print의 `滴下|物)`처럼 닫는 괄호를 앞 글자와 묶는다.
                let utf16_pos = if i < char_offsets.len() {
                    char_offsets[i]
                } else {
                    i as u32
                };
                let style_id = find_active_char_shape(char_shapes, utf16_pos);
                current_lang = detect_lang_category(ch);
                let ts = metric_scope.try_style(styles, style_id, current_lang, i, storage)?;
                let fs = token_line_font_size(styles, style_id);
                // [#7702] 첫가끝 자모(초성+중성(+종성))는 한 글자다 — 옛한글 `ᄒᆞᆫ` 을 자모마다
                // 한 글자 폭으로 재면 줄을 두 글자 일찍 끊는다. 그리기(`split_into_clusters`)처럼
                // 묶어 잰다.
                let cluster_end = hangul_jamo_cluster_end(text_chars, i);
                let mut single = [0u8; 4];
                let display = metric_display(&text_chars[i..cluster_end], &mut single, storage)?;
                let mut w = line_break_text_width(&display, &ts)
                    + (i..cluster_end)
                        .map(|idx| inline_width_px_at(inline_controls, idx, styles))
                        .sum::<f64>();
                // 글자 모드에서도 **줄 머리 금칙**을 지킨다.
                //
                // 어절 모드(위 분기)만 후행 금칙 문자를 앞 토큰에 흡수하고 있어, 글자 모드
                // 문단은 쉼표·가운뎃점이 다음 줄 첫 글자로 내려갔다. 한글은 같은 문단 설정에서도
                // 그렇게 조판하지 않는다 — 실측: 원본 파일 284줄 중 줄머리 금칙 0건,
                // 우리 재조판 291줄 중 6건(", 생산성 정체를…" · "·경쟁하면서…").
                // 저장된 사다리가 있는 문서는 그 값을 쓰므로 영향이 없고, 편집·붙여넣기처럼
                // 다시 조판하는 경우에만 달라진다.
                let start = i;
                i = cluster_end;
                while i < text_len
                    && is_line_start_forbidden(text_chars[i])
                    && text_chars[i] != '\n'
                    && text_chars[i] != '\t'
                {
                    let follow_pos = if i < char_offsets.len() {
                        char_offsets[i]
                    } else {
                        i as u32
                    };
                    let follow_style = find_active_char_shape(char_shapes, follow_pos);
                    // [#7702] 흡수한 글자도 제 슬롯으로 잰다 — `·` 는 앞 글자가 한글이어도
                    // 영문 슬롯이다(어절 모드 갈래와 같은 규칙).
                    let follow_lang = if is_lang_neutral(text_chars[i]) {
                        current_lang
                    } else {
                        detect_lang_category(text_chars[i])
                    };
                    let follow_ts =
                        metric_scope.try_style(styles, follow_style, follow_lang, i, storage)?;
                    w += reflow_scalar_width(text_chars[i], &follow_ts)
                        + inline_width_px_at(inline_controls, i, styles);
                    i += 1;
                }
                storage.push(
                    &mut tokens,
                    BreakToken::Text {
                        start_idx: start,
                        end_idx: i,
                        base_width: w,
                        width: w,
                        max_font_size: fs,
                        base_char_widths: vec![],
                        char_widths: vec![],
                    },
                )?;
                continue;
            }
        }

        // 라틴 단어 또는 글자
        if is_latin(ch) {
            if english_break_unit == 0 || english_break_unit == 1 {
                // 단어/하이픈 모드: 연속 라틴 문자를 하나의 토큰으로
                let start = i;
                let mut max_fs = 0.0f64;

                while i < text_len {
                    let c = text_chars[i];
                    if soft_hyphen_control && c == '\u{00AD}' {
                        break;
                    }
                    if c == ' ' || c == '\n' || c == '\t' {
                        break;
                    }
                    if !is_latin(c) && !stays_in_latin_word(c) {
                        break;
                    }
                    // 하이픈 모드: 하이픈에서 분할 (하이픈 포함 후 분리)
                    if english_break_unit == 1 && c == '-' && i > start {
                        let utf16_pos = if i < char_offsets.len() {
                            char_offsets[i]
                        } else {
                            i as u32
                        };
                        let style_id = find_active_char_shape(char_shapes, utf16_pos);
                        let lang = 1usize; // English
                        let ts = metric_scope.try_style(styles, style_id, lang, i, storage)?;
                        let fs = token_line_font_size(styles, style_id);
                        if fs > max_fs {
                            max_fs = fs;
                        }
                        i += 1;
                        break; // 하이픈 뒤에서 분할
                    }

                    let utf16_pos = if i < char_offsets.len() {
                        char_offsets[i]
                    } else {
                        i as u32
                    };
                    let style_id = find_active_char_shape(char_shapes, utf16_pos);
                    let lang = if is_lang_neutral(c) {
                        current_lang
                    } else {
                        current_lang = 1; // English
                        1
                    };
                    let ts = metric_scope.try_style(styles, style_id, lang, i, storage)?;
                    let fs = token_line_font_size(styles, style_id);
                    if fs > max_fs {
                        max_fs = fs;
                    }
                    i += 1;
                }

                if i > start {
                    let (width, _) = try_measure_token_chars(
                        &metric_scope,
                        &text_chars[start..i],
                        start,
                        char_offsets,
                        char_shapes,
                        styles,
                        current_lang,
                        inline_controls,
                        false,
                        storage,
                    )?;
                    // 개별 글자 폭 수집 (char_level_break용)
                    let mut cw = storage.vec(i - start)?;
                    for ci in start..i {
                        let c = text_chars[ci];
                        let u16p = if ci < char_offsets.len() {
                            char_offsets[ci]
                        } else {
                            ci as u32
                        };
                        let sid = find_active_char_shape(char_shapes, u16p);
                        let lang = if is_lang_neutral(c) { current_lang } else { 1 };
                        let ts = metric_scope.try_style(styles, sid, lang, ci, storage)?;
                        cw.push(
                            reflow_scalar_width(c, &ts)
                                + inline_width_px_at(inline_controls, ci, styles),
                        );
                    }
                    storage.push(
                        &mut tokens,
                        BreakToken::Text {
                            start_idx: start,
                            end_idx: i,
                            base_width: width,
                            width,
                            max_font_size: max_fs,
                            base_char_widths: storage.copy_slice(&cw)?,
                            char_widths: cw,
                        },
                    )?;
                }
                continue;
            } else {
                // 글자 모드
                let utf16_pos = if i < char_offsets.len() {
                    char_offsets[i]
                } else {
                    i as u32
                };
                let style_id = find_active_char_shape(char_shapes, utf16_pos);
                current_lang = 1;
                let ts = metric_scope.try_style(styles, style_id, current_lang, i, storage)?;
                let fs = token_line_font_size(styles, style_id);
                let w =
                    reflow_scalar_width(ch, &ts) + inline_width_px_at(inline_controls, i, styles);
                storage.push(
                    &mut tokens,
                    BreakToken::Text {
                        start_idx: i,
                        end_idx: i + 1,
                        base_width: w,
                        width: w,
                        max_font_size: fs,
                        base_char_widths: vec![],
                        char_widths: vec![],
                    },
                )?;
                i += 1;
                continue;
            }
        }

        // 기타 문자 (기호, NonBreakingSpace 등): 개별 Text 토큰
        {
            let utf16_pos = if i < char_offsets.len() {
                char_offsets[i]
            } else {
                i as u32
            };
            let style_id = find_active_char_shape(char_shapes, utf16_pos);
            let lang = if is_lang_neutral(ch) {
                current_lang
            } else {
                let detected = detect_lang_category(ch);
                current_lang = detected;
                detected
            };
            let ts = metric_scope.try_style(styles, style_id, lang, i, storage)?;
            let fs = token_line_font_size(styles, style_id);
            let w = reflow_scalar_width(ch, &ts) + inline_width_px_at(inline_controls, i, styles);
            storage.push(
                &mut tokens,
                BreakToken::Text {
                    start_idx: i,
                    end_idx: i + 1,
                    base_width: w,
                    width: w,
                    max_font_size: fs,
                    base_char_widths: vec![],
                    char_widths: vec![],
                },
            )?;
            i += 1;
        }
    }

    Ok(tokens)
}

/// 모든 토큰 분기가 원문 슬롯을 보존하며 동일한 표시 글리프를 측정한다.
fn reflow_scalar_width(ch: char, style: &crate::renderer::TextStyle) -> f64 {
    let display = super::verified_pua_replay_scalar(ch).unwrap_or(ch);
    let mut bytes = [0u8; 4];
    line_break_text_width(display.encode_utf8(&mut bytes), style)
}

/// 토큰 텍스트의 폭을 글자별 언어 인식 측정으로 합산한다.
fn measure_token_width(
    metric_scope: &ParagraphMetricScope,
    text: &str,
    start_char_idx: usize,
    char_offsets: &[u32],
    char_shapes: &[CharShapeRef],
    styles: &ResolvedStyleSet,
    default_lang: usize,
    inline_controls: &[FlowInlineControl],
) -> f64 {
    let mut iter = text.chars();
    let first = iter.next();
    if let Some(first) = first.filter(|_| iter.clone().next().is_none()) {
        return match try_measure_token_chars(
            metric_scope,
            std::slice::from_ref(&first),
            start_char_idx,
            char_offsets,
            char_shapes,
            styles,
            default_lang,
            inline_controls,
            false,
            &crate::renderer::style_resolver::storage::Unbounded,
        ) {
            Ok((width, _)) => width,
            Err(never) => match never {},
        };
    }
    let chars: Vec<_> = text.chars().collect();
    match try_measure_token_chars(
        metric_scope,
        &chars,
        start_char_idx,
        char_offsets,
        char_shapes,
        styles,
        default_lang,
        inline_controls,
        false,
        &crate::renderer::style_resolver::storage::Unbounded,
    ) {
        Ok((width, _)) => width,
        Err(never) => match never {},
    }
}

/// Scalar display uses the shared mapping without per-glyph heap strings.
fn metric_display<'a, S: crate::renderer::style_resolver::storage::Storage>(
    chars: &[char],
    single: &'a mut [u8; 4],
    storage: &S,
) -> Result<std::borrow::Cow<'a, str>, S::Error> {
    if let [scalar] = chars {
        let scalar = super::verified_pua_replay_scalar(*scalar).unwrap_or(*scalar);
        return Ok(std::borrow::Cow::Borrowed(scalar.encode_utf8(single)));
    }
    Ok(std::borrow::Cow::Owned(
        storage.chars(
            chars
                .iter()
                .copied()
                .map(|c| super::verified_pua_replay_scalar(c).unwrap_or(c)),
        )?,
    ))
}

/// 토큰 전체 폭과, **그 합을 이루는 글자별 폭**을 함께 낸다.
///
/// 줄 나눔은 토큰이 통째로 들어갈 때는 합만 쓰고, 안 들어갈 때는 글자 단위 폴백에서
/// 개별 폭을 쓴다. 두 값이 같은 순회에서 나와야 한 토큰을 두 잣대로 재지 않는다.
/// 합은 종전 `measure_token_width` 와 같은 순서로 누적하므로 값이 바뀌지 않는다.
fn try_measure_token_chars<S: crate::renderer::style_resolver::storage::Storage>(
    metric_scope: &ParagraphMetricScope,
    chars: &[char],
    start_char_idx: usize,
    char_offsets: &[u32],
    char_shapes: &[CharShapeRef],
    styles: &ResolvedStyleSet,
    default_lang: usize,
    inline_controls: &[FlowInlineControl],
    retain_widths: bool,
    storage: &S,
) -> Result<(f64, Vec<f64>), S::Error> {
    let mut total = 0.0;
    let mut char_widths = if retain_widths {
        storage.vec(chars.len())?
    } else {
        Vec::new()
    };
    let mut current_lang = default_lang;
    let mut offset = 0;
    while offset < chars.len() {
        let ch = chars[offset];
        let idx = start_char_idx + offset;
        // [#7702] 첫가끝 자모 묶음은 한 글자 폭을 첫 자모에 주고 나머지는 0 으로 둔다
        // (글자별 폭 배열의 칸 수는 글자 수와 같아야 한다).
        let cluster_end = hangul_jamo_cluster_end(&chars, offset);
        let utf16_pos = if idx < char_offsets.len() {
            char_offsets[idx]
        } else {
            idx as u32
        };
        let style_id = find_active_char_shape(char_shapes, utf16_pos);
        let lang = if is_lang_neutral(ch) {
            current_lang
        } else {
            let detected = detect_lang_category(ch);
            current_lang = detected;
            detected
        };
        let ts = metric_scope.try_style(styles, style_id, lang, idx, storage)?;
        // 원문과 언어 슬롯은 유지하고 paint와 같은 1:1 표시 글리프로 잰다.
        let mut single = [0u8; 4];
        let display = metric_display(&chars[offset..cluster_end], &mut single, storage)?;
        let width =
            line_break_text_width(&display, &ts) + inline_width_px_at(inline_controls, idx, styles);
        total += width;
        if retain_widths {
            char_widths.push(width);
        }
        for tail in offset + 1..cluster_end {
            let tail_width = inline_width_px_at(inline_controls, start_char_idx + tail, styles);
            total += tail_width;
            if retain_widths {
                char_widths.push(tail_width);
            }
        }
        offset = cluster_end;
    }
    Ok((total, char_widths))
}

/// [#7702] `start` 에서 시작하는 첫가끝 자모 묶음(초성 + 중성 (+ 종성))의 끝 (배타).
/// 초성으로 시작하지 않거나 중성이 따르지 않으면 한 글자다. 그리기의 클러스터
/// (`split_into_clusters`)와 같은 묶음이다.
///
/// 한자 뒤의 이체자 선택자(IVS)도 기저 한자와 한 묶음으로 잰다. 따로 재면 IVS가
/// 기저 한자 없는 홀로 놓인 IVS(1em)로 측정되어 배치(0.5em)와 어긋난다.
fn hangul_jamo_cluster_end(chars: &[char], start: usize) -> usize {
    if crate::renderer::layout::is_ideographic_variation_pair(chars, start) {
        return start + 2;
    }
    let is_choseong =
        |c: char| ('\u{1100}'..='\u{115F}').contains(&c) || ('\u{A960}'..='\u{A97F}').contains(&c);
    let is_jungseong =
        |c: char| ('\u{1160}'..='\u{11A7}').contains(&c) || ('\u{D7B0}'..='\u{D7C6}').contains(&c);
    let is_jongseong =
        |c: char| ('\u{11A8}'..='\u{11FF}').contains(&c) || ('\u{D7CB}'..='\u{D7FB}').contains(&c);
    if !chars.get(start).is_some_and(|&c| is_choseong(c)) {
        return start + 1;
    }
    let mut end = start + 1;
    if chars.get(end).is_some_and(|&c| is_jungseong(c)) {
        end += 1;
        if chars.get(end).is_some_and(|&c| is_jongseong(c)) {
            end += 1;
        }
    }
    end
}

fn inline_width_px_at(
    inline_controls: &[FlowInlineControl],
    char_idx: usize,
    styles: &ResolvedStyleSet,
) -> f64 {
    // 스타일의 px 메트릭과 같은 배율로 원본 제어문의 HWPUNIT을 해소한다.
    let dpi = styles.resolved_dpi.unwrap_or(crate::renderer::DEFAULT_DPI);
    inline_controls
        .iter()
        .filter(|control| control.char_position == char_idx)
        .map(|control| hwpunit_to_px(control.width_hwp, dpi))
        .sum()
}

/// 기존 scalar tokenization과 같은 문자별 base pen을 만든 뒤, 그 입력 전체를
/// transaction-shared paragraph measurement cache에 건넨다.
fn prepare_paragraph_projection(
    para: &Paragraph,
    text_chars: &[char],
    styles: &ResolvedStyleSet,
    space_metric: SpaceMetric,
    inline_controls: &[FlowInlineControl],
) -> Option<PreparedParagraphProjection> {
    if text_chars.is_empty() {
        return None;
    }
    let mut current_lang = 0usize;
    let mut base_positions = Vec::with_capacity(text_chars.len().saturating_add(1));
    let metric_scope = ParagraphMetricScope::new(text_chars, styles)
        .with_space_metric(space_metric)
        .with_source_scalars(SourceScalars::of(para));
    let mut kerning_scalar_styles = Vec::with_capacity(text_chars.len());
    let mut shaping_scalar_styles = Vec::with_capacity(text_chars.len());
    let mut hard_boundaries = vec![false; text_chars.len().saturating_add(1)];
    let mut pen = 0.0f64;
    base_positions.push(pen);

    for (index, character) in text_chars.iter().copied().enumerate() {
        let language_index = if is_lang_neutral(character) {
            current_lang
        } else {
            let detected = detect_lang_category(character);
            current_lang = detected;
            detected
        };
        let utf16_pos = para
            .char_offsets
            .get(index)
            .copied()
            .unwrap_or(index as u32);
        let char_shape_id = find_active_char_shape(&para.char_shapes, utf16_pos);
        let text_style = metric_scope.style(styles, char_shape_id, language_index, index);
        let base_font_size = text_style.effective_font_size();
        let effective_font_size_px = text_style.script_font_size(base_font_size);
        let width_ratio = if text_style.ratio > 0.0 {
            text_style.ratio
        } else {
            1.0
        };
        let slot = crate::renderer::kerning::ExactFontSlot::new(char_shape_id, language_index);
        kerning_scalar_styles.push(crate::renderer::kerning::KerningParagraphScalarStyle {
            slot,
            requested: text_style.kerning,
            effective_font_size_px,
            width_ratio,
        });
        shaping_scalar_styles.push(
            crate::renderer::shaping_paragraph::HorizontalShapingParagraphScalarStyle {
                slot,
                effective_font_size_px,
                width_ratio,
                letter_spacing_px: text_style.letter_spacing,
                kerning: text_style.kerning,
                bold: text_style.bold,
                italic: text_style.italic,
                superscript: text_style.superscript,
                subscript: text_style.subscript,
            },
        );

        let scalar_width = match character {
            '\u{FFFC}'
                if inline_controls
                    .iter()
                    .any(|control| control.char_position == index) =>
            {
                0.0
            }
            '\t' | '\n' | '\r' => 0.0,
            ' ' => space_metric.space_advance(&text_style),
            _ => reflow_scalar_width(character, &text_style),
        } + inline_width_px_at(inline_controls, index, styles);
        pen += scalar_width.max(0.0);
        base_positions.push(pen);
    }

    for control in inline_controls {
        let boundary = control.char_position.min(text_chars.len());
        hard_boundaries[boundary] = true;
        if boundary < text_chars.len() {
            hard_boundaries[boundary + 1] = true;
        }
    }
    Some(PreparedParagraphProjection {
        base_positions,
        kerning_scalar_styles,
        shaping_scalar_styles,
        hard_boundaries,
    })
}

fn prepare_paragraph_kerning(
    para: &Paragraph,
    text_chars: &[char],
    styles: &ResolvedStyleSet,
    space_metric: SpaceMetric,
    inline_controls: &[FlowInlineControl],
) -> Option<PreparedParagraphKerning> {
    // 모델 한 칸→표시 여러 글자의 값은 현재 scalar 커닝 투영의 지원 범위 밖이다.
    if !para.layout_field_values.is_empty() {
        return None;
    }
    let paragraph_requests_kerning = if para.char_shapes.is_empty() {
        styles
            .char_styles
            .first()
            .is_some_and(|style| style.kerning)
    } else {
        para.char_shapes.iter().any(|shape| {
            styles
                .char_styles
                .get(shape.char_shape_id as usize)
                .is_some_and(|style| style.kerning)
        })
    };
    if !paragraph_requests_kerning {
        return None;
    }
    let context = styles.kerning_measurement_context.as_ref()?.clone();
    let projection =
        prepare_paragraph_projection(para, text_chars, styles, space_metric, inline_controls)?;
    if !projection
        .kerning_scalar_styles
        .iter()
        .any(|style| style.requested)
    {
        return None;
    }
    let measurement = context.paragraph_measurement(
        &para.text,
        projection.base_positions.into(),
        &projection.kerning_scalar_styles,
        &projection.hard_boundaries,
    );
    if measurement.disposition
        != crate::renderer::kerning::KerningParagraphMeasurementDisposition::PairAdjusted
    {
        return None;
    }

    Some(PreparedParagraphKerning {
        context,
        scalar_styles: projection.kerning_scalar_styles,
        hard_boundaries: projection.hard_boundaries,
        measurement,
    })
}

fn has_rtl_or_bidi_control(text: &str) -> bool {
    text.chars().any(|character| {
        matches!(
            character as u32,
            0x0590..=0x08FF
                | 0xFB1D..=0xFDFF
                | 0xFE70..=0xFEFF
                | 0x10800..=0x10FFF
                | 0x1E800..=0x1EEFF
                | 0x200E..=0x200F
                | 0x202A..=0x202E
                | 0x2066..=0x2069
        )
    })
}

/// Run Q2-C only at the opt-in composition boundary and retain the exact Arc
/// returned by the transaction.  Every malformed or unsupported input maps to
/// `None`; the legacy `ComposedParagraph` fields are never rewritten here.
pub(super) fn compose_horizontal_shaping_handoff(
    para: &Paragraph,
    composed: &ComposedParagraph,
    styles: &ResolvedStyleSet,
) -> Option<std::sync::Arc<crate::renderer::shaping_paragraph::HorizontalShapingLineOutcome>> {
    let kerning_context = styles.kerning_measurement_context.as_ref()?;
    let shaping_context = styles.horizontal_shaping_context.as_ref()?;
    if kerning_context.registry_generation() != shaping_context.registry_generation() {
        return None;
    }
    let q2_candidate =
        crate::renderer::shaping_paragraph::is_bounded_horizontal_shaping_candidate_text(
            &para.text,
        );
    if !q2_candidate && shaping_context.instance_request_count() == 0 {
        return None;
    }

    let text_chars = styles.body_chars(&para.text).collect::<Vec<_>>();
    let inline_controls = flow_inline_controls(para, styles);
    let projection = prepare_paragraph_projection(
        para,
        &text_chars,
        styles,
        SpaceMetric::Stored,
        &inline_controls,
    )?;
    let kerning_measurement = kerning_context.paragraph_measurement(
        &para.text,
        projection.base_positions.as_slice().into(),
        &projection.kerning_scalar_styles,
        &projection.hard_boundaries,
    );
    let (fallback_positions, fallback_owner) = if kerning_measurement.disposition
        == crate::renderer::kerning::KerningParagraphMeasurementDisposition::PairAdjusted
    {
        (
            kerning_measurement.positions(),
            crate::renderer::shaping_paragraph::HorizontalShapingFallbackOwner::W9K1,
        )
    } else {
        (
            projection.base_positions.as_slice(),
            crate::renderer::shaping_paragraph::HorizontalShapingFallbackOwner::ExistingK0,
        )
    };

    let code_point_count = text_chars.len();
    let mut candidate_boundaries = composed
        .lines
        .iter()
        .map(|line| line.char_start)
        .chain(std::iter::once(code_point_count))
        .collect::<Vec<_>>();
    candidate_boundaries.sort_unstable();
    candidate_boundaries.dedup();
    if candidate_boundaries
        .iter()
        .any(|index| *index > code_point_count)
    {
        return None;
    }
    let available_widths_px = composed
        .lines
        .iter()
        .map(|line| hwpunit_to_px(line.segment_width, 96.0))
        .collect::<Vec<_>>();
    if available_widths_px.is_empty()
        || available_widths_px
            .iter()
            .any(|width| !width.is_finite() || *width <= 0.0)
    {
        return None;
    }

    let composed_text = composed
        .lines
        .iter()
        .flat_map(|line| line.runs.iter())
        .map(|run| run.text.as_str())
        .collect::<String>();
    let has_char_overlap = composed
        .lines
        .iter()
        .flat_map(|line| line.runs.iter())
        .any(|run| run.char_overlap.is_some());
    let para_style = styles.para_styles.get(para.para_shape_id as usize);
    let paragraph = crate::renderer::shaping_paragraph::HorizontalShapingParagraphRequest {
        attempt_id_base: 1,
        text: &para.text,
        fallback_positions,
        scalar_styles: &projection.shaping_scalar_styles,
        hard_boundaries: &projection.hard_boundaries,
        fallback_owner,
        model_text_matches_shaping_text: composed_text == para.text,
        horizontal_ltr_bidi0: !has_rtl_or_bidi_control(&para.text),
        condense_min_space: para_style
            .map(|style| style.condense_min_space)
            .unwrap_or(0),
        has_inline_controls: !para.controls.is_empty(),
        has_tabs: para.text.contains('\t'),
        has_rotation: false,
        has_char_overlap,
    };
    let request = crate::renderer::shaping_paragraph::HorizontalShapingLineRequest {
        paragraph,
        candidate_boundaries: &candidate_boundaries,
        available_widths_px: &available_widths_px,
    };
    let outcome = if q2_candidate {
        let mut transaction = shaping_context.transaction();
        std::sync::Arc::new(
            crate::renderer::shaping_paragraph::run_horizontal_shaping_line_transaction(
                &mut transaction,
                &request,
            ),
        )
    } else {
        let line = composed.lines.first()?;
        let run = line.runs.first()?;
        if composed.lines.len() != 1
            || line.runs.len() != 1
            || line.has_line_break
            || line.char_start != 0
            || run.text != para.text
            || run.display_text.is_some()
        {
            return None;
        }
        let slot = projection.shaping_scalar_styles.first()?.slot;
        let mut transaction = shaping_context.explicit_instance_transaction(slot).ok()?;
        // An explicit default remains distinct in the request registry and
        // shaping cache, but must not widen the product activation surface.
        // Returning to the existing composer here preserves Q2 pixels and
        // geometry; only a canonical non-default instance may publish the
        // Q3-E portable pair.
        if transaction.is_default_instance() {
            return None;
        }
        if !crate::renderer::shaping_paragraph::is_bounded_explicit_instance_candidate_text(
            &para.text,
        ) {
            return None;
        }
        std::sync::Arc::new(
            crate::renderer::shaping_paragraph::run_bounded_explicit_instance_line_transaction(
                &mut transaction,
                &request,
            ),
        )
    };
    crate::renderer::shaping_composition::retain_qualified_horizontal_shaping_outcome(outcome)
}

fn apply_paragraph_kerning_to_tokens(
    tokens: &mut [BreakToken],
    measurement: &crate::renderer::kerning::KerningParagraphMeasurement,
) -> Option<()> {
    for token in tokens {
        let BreakToken::Text {
            start_idx,
            end_idx,
            width,
            char_widths,
            ..
        } = token
        else {
            continue;
        };
        *width = measurement.range_width(*start_idx, *end_idx)?;
        *char_widths = (*start_idx..*end_idx)
            .map(|index| measurement.range_width(index, index + 1))
            .collect::<Option<Vec<_>>>()?;
    }
    Some(())
}

/// px를 HWPUNIT(i32)로 변환 (내림, DPI=96 기준: px * 75)
///
/// [#7702] 정수 HWPUNIT 인 폭(예: 880 HU = 11.7333…px)이 부동소수 오차로 그 아래에
/// 놓이면 절삭이 한 단위를 잃는다. 오차 범위 안이면 그 정수로 본다.
#[inline]
fn to_hwp(px: f64) -> i32 {
    let scaled = px * 75.0;
    let nearest = scaled.round();
    if (scaled - nearest).abs() <= 1e-6 {
        nearest as i32
    } else {
        scaled as i32
    }
}

/// [#7418] 이 공백 앞에 같은 줄의 글자가 하나도 없는가 — 줄 맨 앞 공백.
///
/// 한/글은 줄 맨 앞 공백을 condense 로 줄이지 않는다. 문단 첫 줄의 들여 쓴 공백
/// 0·2·4·6 개를 condense 50·75 로 바꾼 합성 문단 8개의 줄 끊음을 한/글 2024 가
/// 저장한 줄과 맞대면, 맨 앞 공백을 줄이지 않는 모형만 8/8 로 맞는다(줄이는 모형 2/8).
fn space_is_line_leading(text_chars: &[char], line_start: usize, space_idx: usize) -> bool {
    text_chars
        .get(line_start..space_idx)
        .is_none_or(|before| before.iter().all(|c| *c == ' '))
}

/// 자간 적용 전 공백 폭에서 구한 압축 예산. 줄의 모든 공백을 합산하기 전에는
/// HWPUNIT의 100분의 1까지 유지한다.
fn condense_space_budget(space_width_hwp: i32, percent: u8) -> i64 {
    i64::from(space_width_hwp.max(0)) * i64::from(percent.min(75))
}

pub(crate) fn whole_space_savings_hwp(budget: i64) -> i32 {
    (budget / 100).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// 실제 배치도 줄 수용과 같은 원본 HU 공백 예산을 소비한다.
pub(crate) fn condense_space_budget_for_px(space_width_px: f64, percent: u8, dpi: f64) -> i64 {
    let source_width = to_hwp(space_width_px * crate::renderer::DEFAULT_DPI / dpi);
    condense_space_budget(source_width, percent)
}

/// 이어진 공백을 모두 최소값까지 줄이면 바로 뒤 낱말까지 줄에 드는지 본다.
fn word_after_spaces_fits(
    tokens: &[BreakToken],
    mut width_hwp: i32,
    mut condense_budget: i64,
    condense_min_space: u8,
    fits: impl Fn(i32, FitWidthHwp, i64) -> bool,
) -> bool {
    for token in tokens {
        match token {
            BreakToken::Space {
                width,
                condense_base,
                inline_width,
                ..
            } if *inline_width == 0.0 => {
                width_hwp += to_hwp(*width);
                condense_budget +=
                    condense_space_budget(to_hwp(*condense_base), condense_min_space);
            }
            BreakToken::Text { base_width, .. } => {
                return fits(width_hwp, FitWidthHwp(to_hwp(*base_width)), condense_budget);
            }
            _ => return false,
        }
    }
    false
}

fn condensed_line_width_hwp(width_hwp: i32, space_savings_hwp: i32) -> i32 {
    width_hwp - space_savings_hwp
}

/// 낱말 사이 첫 구분 공백은 뒤의 작성 공백과 같은 종료 컷이 아니다.
/// 독립 한컴 Print의 맑은 고딕/HFT 대조에서는 첫 구분 공백이 넘쳐도
/// 다음 공백까지 앞줄에 걸고, 나머지 작성 공백만 다음 줄에서 전진한다.
/// 문단 끝·명시적 개행·앞줄에서 이월된 공백과 개체 슬롯은 기존 계약을 유지한다.
fn first_interword_separator(
    tokens: &[BreakToken],
    token_index: usize,
    text_chars: &[char],
    line_start: usize,
) -> bool {
    let Some(BreakToken::Space {
        idx, inline_width, ..
    }) = tokens.get(token_index)
    else {
        return false;
    };
    if *idx <= line_start
        || *inline_width != 0.0
        || text_chars.get(*idx) != Some(&' ')
        || !text_chars
            .get(idx - 1)
            .is_some_and(|ch| !ch.is_whitespace() && !ch.is_control() && *ch != '\u{FFFC}')
    {
        return false;
    }
    let mut next_index = idx + 1;
    let mut additional_space = false;
    for token in tokens.iter().skip(token_index + 1) {
        match token {
            BreakToken::Space {
                idx, inline_width, ..
            } if *idx == next_index
                && *inline_width == 0.0
                && text_chars.get(*idx) == Some(&' ') =>
            {
                additional_space = true;
                next_index += 1;
            }
            BreakToken::Text {
                start_idx,
                end_idx,
                width,
                ..
            } => {
                return additional_space
                    && *start_idx == next_index
                    && end_idx > start_idx
                    && *width > 0.0;
            }
            _ => return false,
        }
    }
    false
}

/// Hancom absorbs the first overflowing blank at the end of the row, then
/// continues the remaining blanks on the next row (#7168). A visible inline
/// object at that offset must instead move with its space. Both fill paths use
/// this cut so ownership is not guessed separately during projection.
pub(crate) fn overflowing_space_cut(
    line_start: usize,
    space_idx: usize,
    width_hwp: i32,
    savings_hwp: i32,
    available_hwp: i32,
    // 공백 앞에 놓인 개체의 끝(개체가 없으면 None)과 그 시점까지의 condense 절감.
    inline_object_end: Option<(i32, i32)>,
) -> Option<usize> {
    if condensed_line_width_hwp(width_hwp, savings_hwp) <= available_hwp {
        None
    } else if inline_object_end.is_none_or(|(object_end_hwp, object_savings_hwp)| {
        // [#7840] 개체 자체는 줄 끝에 걸 수 없지만, 개체가 상자 안에 들어가면 넘치는 것은
        // 뒤따르는 공백뿐이고 그 공백은 다른 공백처럼 줄 끝에 건다 — 156465345 꼬리말:
        // 로고 셋이 48112 HU 로 48190 상자 안에 들지만 마지막 공백 432 HU 까지 더해
        // 넘친다고 판정해 셋째 로고를 둘째 줄로 내렸다(한/글은 한 줄, x=632.5px).
        condensed_line_width_hwp(object_end_hwp, object_savings_hwp) <= available_hwp
    }) {
        Some(space_idx + 1)
    } else if space_idx > line_start {
        Some(space_idx)
    } else {
        // Oversized first objects still belong to the object overflow policy.
        None
    }
}

// 한컴은 HWPUNIT 정수 양자화 시 미세한 반올림 차이를 허용한다.
// 이 값 이내의 초과는 줄에 포함한다.
//
// 15 는 실측보다 작았다. 한컴이 저장한 조판을 우리 폭 지표로 되재면, 한컴이 **받아들인**
// 줄들이 상자를 38·113·188 HWPUNIT 씩 넘는다(간격 75 HU = 1px — 줄 안 run 수에 따른
// 추정 오차 누적으로 보인다). 줄바꿈은 실제 글꼴이 아니라 엔진의 폭 **추정**으로 정해지므로
// 이 여유가 그 추정 오차를 흡수하는 자리다. 15 에서는 한컴이 담은 줄을 우리가 잘라
// 줄마다 마지막 글자가 밀렸다.
// 실측 스윕(재조판 ↔ 한컴 저장 조판 줄 단위 일치율): 15·40 → 65.0% / **50 → 82.3%** /
// 60~100 → 81.6% / 150 → 79.7% / 300 → 74.4%. 너무 키우면 반대로 과하게 담는다.
//
// 🔴 그 50 은 **본문 폭 38,640 HWPUNIT 짜리 줄에서 잰 값**이다. 오차가 줄 안 run 수를 따라
// 쌓이는 것이므로 여유도 상자 폭에 비례해야 한다. 상수로 두면 폭이 14배 좁은 표 칸
// (2,720 HU)에서 글자 폭의 5.5% 나 되는 **진짜 초과**까지 삼켜, 한컴이 두 줄로 쪼개는 문단이
// 한 줄로 남는다(셀 안 여백을 키운 뒤 재조판). 하한 15 는 종전 상수값이라 어떤 상자도
// 그보다 빡빡해지지 않는다.
const LINE_BREAK_TOLERANCE_MIN_HWP: i32 = 15;
const LINE_BREAK_TOLERANCE_MAX_HWP: i32 = 50;
/// 여유 1 HWPUNIT 당 상자 폭 — 38,640 / 50 ≈ 760.
const LINE_BREAK_TOLERANCE_WIDTH_PER_HWP: i32 = 760;

/// 상자 폭에 비례하는 줄바꿈 여유(HWPUNIT).
#[inline]
fn line_break_tolerance_hwp(box_width_hwp: i32) -> i32 {
    (box_width_hwp.max(0) / LINE_BREAK_TOLERANCE_WIDTH_PER_HWP)
        .clamp(LINE_BREAK_TOLERANCE_MIN_HWP, LINE_BREAK_TOLERANCE_MAX_HWP)
}

/// 이 토큰이 줄 안에서 **새 낱말을 시작**하면, 그 앞 공백들 직전까지의 자연폭.
///
/// 바로 앞 토큰이 이 줄의 공백이 아니면 이어지는 글자이므로 `None` 이다.
/// 이월(#3822) 재확인처럼 채움 상태가 없는 자리에서 토큰으로 다시 계산한다.
fn new_word_natural_before_hwp(
    tokens: &[BreakToken],
    token_idx: usize,
    line_start: usize,
    gaps: &[i32],
) -> Option<i32> {
    let mut k = token_idx;
    while k > 0 {
        match &tokens[k - 1] {
            BreakToken::Space { idx, .. } if *idx >= line_start => k -= 1,
            _ => break,
        }
    }
    if k == token_idx {
        return None;
    }
    let width = recalc_width_hwp(tokens, k, line_start, gaps);
    (width > 0).then_some(width)
}

/// Letter spacing is excluded from the fit test and included in the pen.
///
/// The pen already carries every earlier glyph's letter spacing. The fit
/// comparison omits only the candidate token's trailing letter space—one per
/// candidate, not one per character.
///
/// Dropping it from every character instead — the reading a summary of this
/// divergence invites — is arithmetically the single-shape blindness of
/// `compose_lines`' NO_LS fallback, which measures a paragraph with
/// `char_shapes[0]`'s spacing throughout. Measured, it reproduced the retired
/// cell wrap character for character against Hancom's own PDF and cost 12 tests
/// across six unrelated fixture families. At this stage the suite is unchanged.
///
/// Negative spacing is legal, so the sign is not fixed. For non-negative 자간
/// the candidate becomes narrower; under compressed 자간 the omission makes
/// the candidate wider and the fit stricter (`76076_regulatory_analysis` runs
/// `-0.16…-1.76` px).
/// Forced to 0 under an active character grid, which is inert here: every
/// corpus section has `char_grid == 0`.
/// [#7418] 이 글자 모양의 ASCII 구두점을 영문 슬롯으로 재는가
/// ([`ResolvedCharStyle::ascii_punct_latin_slot`]).
///
/// [`ResolvedCharStyle::ascii_punct_latin_slot`]: crate::renderer::style_resolver::ResolvedCharStyle::ascii_punct_latin_slot
fn punct_latin_slot(styles: &ResolvedStyleSet, style_id: u32) -> bool {
    styles
        .char_styles
        .get(style_id as usize)
        .is_some_and(|style| style.ascii_punct_latin_slot)
}

fn fit_test_letter_spacing_trim_hwp(letter_spacing_px: &[f64], token_end_idx: usize) -> i32 {
    if token_end_idx == 0 {
        return 0;
    }
    letter_spacing_px
        .get(token_end_idx - 1)
        .map(|spacing| to_hwp(*spacing))
        .unwrap_or(0)
}

/// 원문 문자별 실제 글리프 자간이다. 선언된 글꼴 크기 비율과 구분한다.
/// 줄 채움과 최종 정렬이 동일한 표시 문자·슬롯·측정 함수를 소비한다.
fn resolved_letter_spacing_px(
    chars: &[char],
    offsets: &[u32],
    shapes: &[CharShapeRef],
    styles: &ResolvedStyleSet,
    space: SpaceMetric,
    source_scalars: SourceScalars<'_>,
) -> Vec<f64> {
    match try_resolved_letter_spacing_px(
        chars,
        offsets,
        shapes,
        styles,
        space,
        source_scalars,
        &Unbounded,
    ) {
        Ok(values) => values,
        Err(never) => match never {},
    }
}

fn try_resolved_letter_spacing_px<S: Storage>(
    text_chars: &[char],
    char_offsets: &[u32],
    char_shapes: &[CharShapeRef],
    styles: &ResolvedStyleSet,
    space_metric: SpaceMetric,
    source_scalars: SourceScalars<'_>,
    storage: &S,
) -> Result<Vec<f64>, S::Error> {
    let mut lang = 0usize;
    let metric_scope = ParagraphMetricScope::try_new(text_chars, styles, storage)?
        .with_space_metric(space_metric)
        .with_source_scalars(source_scalars);
    let mut values = storage.vec(text_chars.len())?;
    for (idx, ch) in text_chars.iter().enumerate() {
        let utf16_pos = char_offsets.get(idx).copied().unwrap_or(idx as u32);
        let style_id = find_active_char_shape(char_shapes, utf16_pos);
        // [#7418] 영문 슬롯으로 재는 구두점은 자간도 영문 슬롯 값이다(`char_width_decision`).
        let char_lang = char_lang_slot(*ch, &mut lang, punct_latin_slot(styles, style_id));
        let spacing_lang = super::punctuation_slots::metric_slot(*ch, char_lang, styles, style_id);
        // 자간이 없는 대부분의 문자에서는 스타일 복제와 재측정을 피한다.
        if resolved_letter_spacing(styles, style_id, spacing_lang) == 0.0 {
            values.push(0.0);
            continue;
        }
        let style = metric_scope.try_style(styles, style_id, char_lang, idx, storage)?;
        values.push(glyph_letter_spacing_advance(
            ch.encode_utf8(&mut [0; 4]),
            &style,
        ));
    }
    Ok(values)
}

fn resolved_paragraph_letter_spacing(
    para: &Paragraph,
    chars: &[char],
    styles: &ResolvedStyleSet,
    space: SpaceMetric,
) -> Vec<f64> {
    match try_resolved_paragraph_letter_spacing(para, chars, styles, space, &Unbounded) {
        Ok(values) => values,
        Err(never) => match never {},
    }
}

fn try_resolved_paragraph_letter_spacing<S: Storage>(
    para: &Paragraph,
    text_chars: &[char],
    styles: &ResolvedStyleSet,
    space_metric: SpaceMetric,
    storage: &S,
) -> Result<Vec<f64>, S::Error> {
    let mut values = try_resolved_letter_spacing_px(
        text_chars,
        &para.char_offsets,
        &para.char_shapes,
        styles,
        space_metric,
        SourceScalars::of(para),
        storage,
    )?;
    for (position, value) in &para.layout_field_values {
        if let Some(spacing) = values.get_mut(*position) {
            let shape = para.char_shape_id_at(*position).unwrap_or(0);
            let lang = value.chars().next().map(detect_lang_category).unwrap_or(0);
            *spacing = resolved_letter_spacing(styles, shape, lang);
        }
    }
    Ok(values)
}

/// fit test 에 쓰는 후보 폭. 펜이 전진하는 폭과 **다른 값**이다.
///
/// [#5678] 종전에는 두 값이 다 `i32` 라 호출부가 아무거나 넘길 수 있었고, 실제로
/// 한 자리만 자간을 뺀 값을 넘겼다. 자간이 0 인 문단에서는 두 값이 같아 어떤 테스트도
/// 차이를 잡지 못했다. 이제 원시 정수는 이 함수에 들어가지 못하고, 호출부는 생성자
/// 이름으로 어느 쪽인지 밝혀야 한다.
///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FitWidthHwp(i32);

impl FitWidthHwp {
    /// 후보 토큰의 마지막 글자 뒤 자간을 뺀 폭. 실사용 fill 이 쓰는 값이다.
    ///
    /// 줄 끝에 오는 글자의 뒤 자간은 그려지지 않으므로 들어가는지 따질 때 빼고 잰다.
    /// 펜은 전체 폭만큼 전진한다.
    fn trimmed(token_width_hwp: i32, letter_spacing_px: &[f64], token_end_idx: usize) -> Self {
        Self(token_width_hwp - fit_test_letter_spacing_trim_hwp(letter_spacing_px, token_end_idx))
    }

    /// 커닝 경계쌍 보정을 fit 판정 폭에 더한다 (#4439 커닝 세션과의 병합점).
    /// 펜 전진 폭에는 더하지 않는다 — fit 판정 전용 축이다.
    fn with_pair_adjustment(self, adjustment_hwp: i32) -> Self {
        Self(self.0 + adjustment_hwp)
    }
}

/// [#7418] 목록 마커를 얹은 줄 나눔 상자: `(가용폭에서 뺄 양, 들여쓰기)`.
/// 마커가 없으면 문단 들여쓰기 그대로다.
fn list_marker_breaker_box(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    indent_px: f64,
) -> (f64, f64) {
    crate::renderer::layout::list_marker_geometry(para, styles)
        .map_or((0.0, indent_px), |geometry| geometry.breaker_box(indent_px))
}

/// 현재 상자와 같은 저장 목록에서 별도 줄에 남은 마지막 음절은
/// 문단 끝 음수 자간을 되돌린 실제 폭으로 흡수 여부를 판정한다.
fn saved_marker_tail_owns_terminal_ink(
    para: &Paragraph,
    paragraph_box: &ParagraphBox,
    styles: &ResolvedStyleSet,
) -> bool {
    if para.line_segs.len() < 2
        || !para.controls.is_empty()
        || para.stored_text_partition_is_dirty()
        || para.text.contains(['\n', '\r'])
        || super::stored_row_fragments::crosses_physical_frame(para)
        || para
            .line_segs
            .iter()
            .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        || !super::stored_word_tail::projects_current_marker_geometry(para, paragraph_box, styles)
    {
        return false;
    }
    let visible = para.text.trim_end();
    visible
        .char_indices()
        .next_back()
        .is_some_and(|(index, ch)| {
            ('\u{ac00}'..='\u{d7a3}').contains(&ch)
                && visible[..index].encode_utf16().count()
                    == para.line_seg_text_start(para.line_segs.len() - 1) as usize
        })
}

/// 토큰이 줄에 들어가는가 — 문단 `condense`(공백 최소값) 규칙 포함.
///
/// [#7418] 한/글은 공백을 condense% 까지 줄여 **이미 시작한 낱말**의 글자를 더 담는다.
/// 그러나 **새 낱말은 앞 줄이 자연폭으로 상자보다 좁을 때만** 시작한다 — 이미 공백을
/// 줄여야 하거나 자연폭으로 꽉 찬 줄에는 새 낱말을 들이지 않는다.
/// `new_word_natural_before_hwp` 는 이 토큰이 새 낱말을 시작할 때 그 앞 공백 직전까지의
/// 자연폭이다(이어지는 글자면 `None`).
///
/// 독립 근거는 한/글 2024 출력이다. condense 0·15·30·50·75, 낱말 길이, 글자/낱말 단위,
/// 글꼴(맑은 고딕·함초롬바탕·한양신명조), 본문/표 칸을 바꾼 합성 문단의 줄 끊음을 이 규칙이
/// 전부 재현한다(본문 208/208, 칸 211/211). 앞 줄이 상자를 **꼭 채운** 경우를 허용하면(≤)
/// 칸 문단이 148/211 로 떨어진다. 종전의 "남은 틈 2.5em 이상일 때만 condense" 문턱은
/// 68/208 줄만 맞았다.
fn text_token_fits_line_hwp(
    current_width_hwp: i32,
    token_width: FitWidthHwp,
    space_budget: i64,
    effective_width_hwp: i32,
    new_word_natural_before_hwp: Option<i32>,
) -> bool {
    text_token_fits_in_line_with_tolerance_hwp(
        current_width_hwp,
        token_width,
        whole_space_savings_hwp(space_budget),
        effective_width_hwp,
        new_word_natural_before_hwp,
        line_break_tolerance_hwp(effective_width_hwp),
    )
}

fn text_token_fits_in_line_with_tolerance_hwp(
    current_width_hwp: i32,
    token_width: FitWidthHwp,
    space_savings_hwp: i32,
    effective_width_hwp: i32,
    new_word_natural_before_hwp: Option<i32>,
    tolerance_hwp: i32,
) -> bool {
    let natural_candidate = current_width_hwp + token_width.0;
    let condensed_candidate = condensed_line_width_hwp(natural_candidate, space_savings_hwp);
    let limit_hwp = effective_width_hwp + tolerance_hwp;
    if natural_candidate <= limit_hwp {
        return true;
    }
    // 공백을 줄여야 들어가는 경우 — 줄바꿈 여유(자연폭 추정 오차 흡수용)를 얹지 않는다.
    // 한/글은 줄인 폭이 상자를 넘으면 받지 않는다: 합성 문단에서 상자를 5·30 HWPUNIT
    // 넘는 줄(여유 50 안)과 80168 49쪽 `…투자ㆍ운` + `용`(여유 31 안)을 모두 거절한다.
    if condensed_candidate > effective_width_hwp {
        return false;
    }
    !new_word_natural_before_hwp.is_some_and(|w| w >= effective_width_hwp)
}

/// Greedy line-fill continuation.
///
/// A visible-text boundary does not always identify the next token: a long
/// `Text` token can continue after an emitted row. Keep the complete state so
/// callers can fill one interval at a time without rediscovering a boundary.
#[derive(Debug, Clone)]
struct FillCursor {
    token_index: usize,
    fallback_char_idx: Option<usize>,
    initial_start_idx: usize,
    line_start_idx: usize,
    lw: i32,
    line_condense_budget: i64,
    line_max_fs: f64,
    is_first_line: bool,
    last_break_token_idx: Option<usize>,
    last_break_char_idx: usize,
    width_at_last_break: i32,
    condense_budget_at_last_break: i64,
    fs_at_last_break: f64,
    /// [#7418] 마지막으로 소비한 토큰이 이 줄의 공백이면, 그 공백 묶음 직전까지의 자연폭.
    /// 다음 글자 토큰이 새 낱말을 시작하는지와 그때 줄이 자연폭 안인지를 판정한다.
    word_gap_natural_hwp: Option<i32>,
    /// 물리 프레임의 폭이 확정되면 추정 메트릭의 초과 허용을 얹지 않는다.
    allow_metric_tolerance: bool,
    /// 문단 끝의 자동 줄바꿈은 마지막 글자의 끝 자간을 제외한 폭으로 판정한다.
    fit_terminal_ink: bool,
    /// 등간격 탭 격자가 속한 단/셀 좌표계의 현재 줄 원점.
    tab_grid_origin_px: Option<f64>,
    finished: bool,
    emitted_any: bool,
}

impl FillCursor {
    fn new(initial_start_idx: usize, initial_is_first_line: bool) -> Self {
        Self {
            token_index: 0,
            fallback_char_idx: None,
            initial_start_idx,
            line_start_idx: initial_start_idx,
            lw: 0,
            line_condense_budget: 0,
            line_max_fs: 0.0,
            is_first_line: initial_is_first_line,
            last_break_token_idx: None,
            last_break_char_idx: 0,
            width_at_last_break: 0,
            condense_budget_at_last_break: 0,
            fs_at_last_break: 0.0,
            word_gap_natural_hwp: None,
            allow_metric_tolerance: true,
            fit_terminal_ink: false,
            tab_grid_origin_px: None,
            finished: false,
            emitted_any: false,
        }
    }

    fn replay_from_boundary(tokens: &[BreakToken], boundary: usize, first_line: bool) -> Self {
        let mut cursor = Self::new(boundary, first_line);
        cursor.token_index = first_token_at_or_after(tokens, boundary);
        if let Some(BreakToken::Text { start_idx, .. }) = tokens.get(cursor.token_index) {
            if boundary > *start_idx {
                cursor.fallback_char_idx = Some(boundary);
            }
        }
        cursor
    }
}

/// [#7702] 줄 나눔이 탭을 전진하는 규칙. 그리기(`text_measurement` 의 탭 전진)와 같은 규칙이다 —
/// 문단 탭 정지는 **단 시작 기준 절대 위치**이고, 정지를 다 지나면 기본 등간격 탭도 단 기준이다.
///
/// 종전 줄 나눔은 탭 정지를 무시하고 줄 시작부터 기본 간격으로만 쟀다. 그래서 문단 왼쪽
/// 여백이나 사용자 탭 정지가 있으면 줄 나눔이 잰 탭 폭과 그려지는 탭 폭이 달랐다
/// (HWP5-nopassword 14쪽: 여백 12.65px · 탭 정지 3328HU 에서 그리기 31.7px, 줄 나눔 47.9px).
///
/// 오른쪽·가운데 탭은 뒤 글의 폭을 알아야 자리가 정해지므로 종전대로 줄 시작 기준 기본
/// 간격으로 잰다.
#[derive(Clone, Copy)]
struct TabFill<'a> {
    default_width_px: f64,
    stops: &'a [crate::renderer::TabStop],
    auto_tab_right: bool,
    /// 첫 줄·다음 줄의 줄 상자 시작 (단 시작 기준 px) — 문단 왼쪽 여백 + 그 줄의 들여쓰기.
    line_origin_px: [f64; 2],
    available_width_px: f64,
    /// 다음 명시 정지가 줄 오른쪽 끝 밖이면 탭 앞뒤 글을 다른 줄로 나누는가(한/글 문서 규칙).
    /// 워드 호환 문서는 줄 나눔이 달라 끈다.
    stop_overflow_wraps: bool,
}

impl<'a> TabFill<'a> {
    fn default_only(default_width_px: f64) -> Self {
        Self {
            default_width_px,
            stops: &[],
            auto_tab_right: false,
            line_origin_px: [0.0, 0.0],
            available_width_px: 0.0,
            stop_overflow_wraps: false,
        }
    }

    fn for_paragraph(
        para_style: Option<&'a ResolvedParaStyle>,
        indent_px: f64,
        available_width_px: f64,
    ) -> Self {
        let Some(style) = para_style else {
            return Self::default_only(0.0);
        };
        Self {
            default_width_px: style.default_tab_width,
            stops: &style.tab_stops,
            auto_tab_right: style.auto_tab_right,
            line_origin_px: [
                style.margin_left + indent_px.max(0.0),
                style.margin_left + (-indent_px).max(0.0),
            ],
            available_width_px,
            stop_overflow_wraps: false,
        }
    }

    /// 한/글 문서(워드 호환 아님)에서만 줄 밖 명시 정지 줄 나눔을 켠다.
    fn with_stop_overflow_wraps(mut self, styles: &ResolvedStyleSet) -> Self {
        self.stop_overflow_wraps = !styles.word_compat_target;
        self
    }

    fn default_width(&self) -> f64 {
        if self.default_width_px > 0.0 {
            self.default_width_px
        } else {
            48.0
        }
    }

    /// 줄 안 위치 `lw_hwp` 의 탭이 끝나는 줄 안 위치(HWPUNIT).
    ///
    /// 줄 안 위치는 정수라 앞 탭이 멈춘 눈금을 px로 되돌리면 눈금보다 조금 작을 수 있다.
    /// 그대로 다음 눈금을 찾으면 같은 자리가 나오므로(기본 탭 4000 에서 28000), 반올림 폭인
    /// 반 HWPUNIT 안의 눈금은 이미 닿은 것으로 본다.
    fn next_hwp(&self, lw_hwp: i32, first_line: bool, origin_override: Option<f64>) -> i32 {
        let lw_px = lw_hwp as f64 / 75.0;
        let next = self.next_hwp_from_px(lw_hwp, lw_px, first_line, origin_override);
        if next > lw_hwp {
            return next;
        }
        self.next_hwp_from_px(lw_hwp, lw_px + 0.5 / 75.0, first_line, origin_override)
    }

    fn next_hwp_from_px(
        &self,
        lw_hwp: i32,
        lw_px: f64,
        first_line: bool,
        origin_override: Option<f64>,
    ) -> i32 {
        let origin = origin_override.unwrap_or(self.line_origin_px[usize::from(!first_line)]);
        let (position, tab_type, _) = crate::renderer::layout::find_next_tab_stop(
            origin + lw_px,
            self.stops,
            self.default_width(),
            self.auto_tab_right,
            self.available_width_px,
            // 그리기의 `text_start_offset`(문단 왼쪽 여백 + 그 줄의 들여쓰기)과 같은 값이다.
            origin,
        );
        match tab_type {
            0 | 3 => to_hwp(position - origin).max(lw_hwp),
            _ => to_hwp(((lw_px / self.default_width()).floor() + 1.0) * self.default_width()),
        }
    }

    /// 내어쓰기 자동 탭까지 포함한 탭 하나의 도착 위치. 줄 채움과 개체 줄 판정이 함께 쓴다.
    fn advance_hwp(
        &self,
        lw_hwp: i32,
        first_line: bool,
        origin_override: Option<f64>,
        auto_left_target: Option<f64>,
    ) -> i32 {
        auto_left_target
            .filter(|target| first_line && to_hwp(*target) > lw_hwp)
            .map(to_hwp)
            .unwrap_or_else(|| self.next_hwp(lw_hwp, first_line, origin_override))
    }

    /// 줄 안 위치 `lw_hwp` 다음의 명시적 왼쪽·가운데·소수점 정지가 줄 오른쪽 끝(`line_width_hwp`)
    /// 밖에 있는가. 정지 좌표는 단 시작 기준이고 줄 오른쪽 끝은 줄 상자 시작 + 줄 폭이다.
    fn explicit_stop_beyond_line(
        &self,
        lw_hwp: i32,
        first_line: bool,
        origin_override: Option<f64>,
        line_width_hwp: i32,
    ) -> bool {
        if !self.stop_overflow_wraps {
            return false;
        }
        let origin = origin_override.unwrap_or(self.line_origin_px[usize::from(!first_line)]);
        let x = origin + lw_hwp as f64 / 75.0;
        let right_edge = origin + line_width_hwp as f64 / 75.0;
        self.stops
            .iter()
            .find(|stop| stop.position > x + 0.5)
            .is_some_and(|stop| stop.tab_type != 1 && stop.position > right_edge + 0.5)
    }
}

/// 내어쓰기 자동 탭의 문단 기준 도착점.
fn auto_left_tab_target(
    style: Option<&super::super::style_resolver::ResolvedParaStyle>,
) -> Option<f64> {
    style
        .filter(|style| style.auto_tab_left)
        .map(|style| -style.indent)
        .filter(|target| *target > 0.0)
}

/// 내어쓰기 자동 탭의 문단 기준 도착점을 줄 채우기 토큰에 전달한다.
fn apply_auto_left_tab_targets(
    tokens: &mut [BreakToken],
    style: Option<&super::super::style_resolver::ResolvedParaStyle>,
) {
    let target = auto_left_tab_target(style);
    for token in tokens {
        if let BreakToken::Tab {
            auto_left_target, ..
        } = token
        {
            *auto_left_target = target;
        }
    }
}

/// Fill all scalar intervals through the resumable greedy continuation.
fn fill_lines(
    tokens: &[BreakToken],
    text_chars: &[char],
    available_width_px: f64,
    indent_px: f64,
    tabs: TabFill<'_>,
    korean_break_unit: u8,
    condense_min_space: u8,
    letter_spacing_px: &[f64],
    initial_start_idx: usize,
    initial_is_first_line: bool,
    allow_metric_tolerance: bool,
    kerning: Option<&mut crate::renderer::kerning::KerningParagraphBreakSession<'_, '_, '_>>,
) -> Vec<LineBreakResult> {
    match try_fill_lines(
        tokens,
        text_chars,
        available_width_px,
        indent_px,
        tabs,
        korean_break_unit,
        condense_min_space,
        letter_spacing_px,
        &[],
        initial_start_idx,
        initial_is_first_line,
        allow_metric_tolerance,
        kerning,
        &Unbounded,
    ) {
        Ok(lines) => lines,
        Err(never) => match never {},
    }
}

fn try_fill_lines<S: Storage>(
    tokens: &[BreakToken],
    text_chars: &[char],
    available_width_px: f64,
    indent_px: f64,
    tabs: TabFill<'_>,
    korean_break_unit: u8,
    condense_min_space: u8,
    letter_spacing_px: &[f64],
    gaps: &[i32],
    initial_start_idx: usize,
    initial_is_first_line: bool,
    allow_metric_tolerance: bool,
    mut kerning: Option<&mut crate::renderer::kerning::KerningParagraphBreakSession<'_, '_, '_>>,
    storage: &S,
) -> Result<Vec<LineBreakResult>, S::Error> {
    let mut cursor = FillCursor::new(initial_start_idx, initial_is_first_line);
    cursor.allow_metric_tolerance = allow_metric_tolerance;
    let mut results = Vec::new();

    while let Some(interval) = fill_one_interval(
        tokens,
        text_chars,
        available_width_px,
        indent_px,
        tabs,
        korean_break_unit,
        condense_min_space,
        letter_spacing_px,
        gaps,
        &mut cursor,
        kerning.as_deref_mut(),
    ) {
        storage.push(&mut results, interval.line)?;
    }

    Ok(results)
}

/// Fill at most one logical row and retain the greedy continuation state.
fn fill_one_interval(
    tokens: &[BreakToken],
    text_chars: &[char],
    available_width_px: f64,
    indent_px: f64,
    tabs: TabFill<'_>,
    korean_break_unit: u8,
    condense_min_space: u8,
    letter_spacing_px: &[f64],
    gaps: &[i32],
    cursor: &mut FillCursor,
    mut kerning: Option<&mut crate::renderer::kerning::KerningParagraphBreakSession<'_, '_, '_>>,
) -> Option<FilledInterval> {
    let allow_metric_tolerance = cursor.allow_metric_tolerance;
    let fits_physical_line = |current, token, space_budget, width, word| {
        text_token_fits_in_line_with_tolerance_hwp(
            current,
            token,
            whole_space_savings_hwp(space_budget),
            width,
            word,
            if allow_metric_tolerance {
                line_break_tolerance_hwp(width)
            } else {
                0
            },
        )
    };
    if cursor.finished {
        return None;
    }

    if tokens.is_empty() {
        cursor.finished = true;
        cursor.emitted_any = true;
        return Some(FilledInterval {
            line: LineBreakResult {
                start_idx: cursor.initial_start_idx,
                end_idx: cursor.initial_start_idx,
                max_font_size: 0.0,
                has_line_break: false,
            },
            termination: FillTermination::ParagraphEnd,
        });
    }

    let eff_w = |first: bool| -> i32 {
        if indent_px > 0.0 {
            if first {
                to_hwp((available_width_px - indent_px).max(1.0))
            } else {
                to_hwp(available_width_px)
            }
        } else if indent_px < 0.0 {
            if first {
                to_hwp(available_width_px)
            } else {
                to_hwp((available_width_px + indent_px).max(1.0))
            }
        } else {
            to_hwp(available_width_px)
        }
    };

    loop {
        if cursor.token_index >= tokens.len() {
            cursor.finished = true;
            let last_end = tokens
                .last()
                .map(|token| match token {
                    BreakToken::Text { end_idx, .. } => *end_idx,
                    BreakToken::DiscretionaryHyphen { idx, .. }
                    | BreakToken::Space { idx, .. }
                    | BreakToken::Tab { idx, .. }
                    | BreakToken::LineBreak { idx } => *idx + 1,
                })
                .unwrap_or(text_chars.len());

            if cursor.line_start_idx <= last_end {
                cursor.emitted_any = true;
                return Some(FilledInterval {
                    line: LineBreakResult {
                        start_idx: cursor.line_start_idx,
                        end_idx: last_end,
                        max_font_size: cursor.line_max_fs,
                        has_line_break: false,
                    },
                    termination: FillTermination::ParagraphEnd,
                });
            }

            if !cursor.emitted_any {
                cursor.emitted_any = true;
                return Some(FilledInterval {
                    line: LineBreakResult {
                        start_idx: cursor.initial_start_idx,
                        end_idx: text_chars.len(),
                        max_font_size: 0.0,
                        has_line_break: false,
                    },
                    termination: FillTermination::ParagraphEnd,
                });
            }
            return None;
        }

        let ti = cursor.token_index;
        match &tokens[ti] {
            BreakToken::DiscretionaryHyphen {
                idx,
                width,
                max_font_size,
            } => {
                let size = cursor.line_max_fs.max(*max_font_size);
                if *idx > cursor.line_start_idx
                    && fits_physical_line(
                        cursor.lw,
                        FitWidthHwp(to_hwp(*width)),
                        cursor.line_condense_budget,
                        eff_w(cursor.is_first_line),
                        None,
                    )
                {
                    cursor.last_break_token_idx = Some(ti);
                    cursor.last_break_char_idx = *idx + 1;
                    // 전진은 0이다. 다음 줄로 넘길 때 표시 하이픈 폭을 빼지 않는다.
                    cursor.width_at_last_break = cursor.lw;
                    cursor.condense_budget_at_last_break = cursor.line_condense_budget;
                    cursor.fs_at_last_break = size;
                }
                cursor.line_max_fs = size;
                cursor.token_index += 1;
            }
            BreakToken::LineBreak { idx } => {
                let result = LineBreakResult {
                    start_idx: cursor.line_start_idx,
                    end_idx: *idx + 1,
                    max_font_size: cursor.line_max_fs,
                    has_line_break: true,
                };
                cursor.line_start_idx = *idx + 1;
                cursor.lw = 0;
                cursor.line_condense_budget = 0;
                cursor.line_max_fs = 0.0;
                cursor.is_first_line = false;
                cursor.last_break_token_idx = None;
                cursor.token_index += 1;
                cursor.emitted_any = true;
                return Some(FilledInterval {
                    line: result,
                    termination: FillTermination::ForcedBreak,
                });
            }
            BreakToken::Tab {
                idx,
                max_font_size,
                auto_left_target,
            } => {
                cursor.word_gap_natural_hwp = None;
                let origin_override = cursor.tab_grid_origin_px.map(|origin| {
                    origin
                        + if (indent_px > 0.0 && cursor.is_first_line)
                            || (indent_px < 0.0 && !cursor.is_first_line)
                        {
                            indent_px.abs()
                        } else {
                            0.0
                        }
                });
                let next_tab_hwp = tabs.advance_hwp(
                    cursor.lw,
                    cursor.is_first_line,
                    origin_override,
                    *auto_left_target,
                );
                if *max_font_size > cursor.line_max_fs {
                    cursor.line_max_fs = *max_font_size;
                }

                // 다음 명시적 왼쪽·가운데 정지가 줄 오른쪽 끝 밖이고 탭 뒤에 글이 이어지면, 한컴은
                // 탭 앞의 글과 탭 뒤의 글을 같은 줄에 두지 않는다(웹한글기안기 인쇄: 줄 폭 5500 HU 에
                // 정지 8840 HU, `가`+탭+`X` 는 `가` / 탭 / `X` 세 줄이고 `X` 는 줄 처음). 탭 앞에 글이
                // 있으면 탭을 다음 줄로 보내고, 줄 처음의 탭이면 탭 뒤에서 줄을 끝낸다. 탭만 있는
                // 문단·문단 끝 탭은 그대로 둔다. 워드 호환 문서는 줄 나눔이 달라 대상에서 뺀다
                // (`TabFill::stop_overflow_wraps`).
                if auto_left_target.is_none()
                    && tokens.len() > ti + 1
                    && tabs.explicit_stop_beyond_line(
                        cursor.lw,
                        cursor.is_first_line,
                        origin_override,
                        eff_w(cursor.is_first_line),
                    )
                {
                    let tab_leads_line = cursor.line_start_idx == *idx;
                    let end_idx = if tab_leads_line { *idx + 1 } else { *idx };
                    let result = LineBreakResult {
                        start_idx: cursor.line_start_idx,
                        end_idx,
                        max_font_size: cursor.line_max_fs,
                        has_line_break: false,
                    };
                    cursor.line_start_idx = end_idx;
                    cursor.lw = 0;
                    cursor.line_condense_budget = 0;
                    cursor.line_max_fs = 0.0;
                    cursor.is_first_line = false;
                    cursor.last_break_token_idx = None;
                    if tab_leads_line {
                        // 탭은 이 줄에 남는다. 탭 앞에 글이 있던 경우는 탭을 다음 줄 처음에서
                        // 다시 읽어 위 규칙(줄 처음의 탭)으로 끝낸다.
                        cursor.token_index += 1;
                    }
                    cursor.emitted_any = true;
                    return Some(FilledInterval {
                        line: result,
                        termination: FillTermination::IntervalFull,
                    });
                }

                if next_tab_hwp > eff_w(cursor.is_first_line) && cursor.line_start_idx < *idx {
                    let result = if cursor.last_break_token_idx.is_some() {
                        let result = LineBreakResult {
                            start_idx: cursor.line_start_idx,
                            end_idx: cursor.last_break_char_idx,
                            max_font_size: cursor.fs_at_last_break,
                            has_line_break: false,
                        };
                        cursor.line_start_idx = cursor.last_break_char_idx;
                        cursor.lw -= cursor.width_at_last_break;
                        cursor.line_condense_budget -= cursor.condense_budget_at_last_break;
                        result
                    } else {
                        let result = LineBreakResult {
                            start_idx: cursor.line_start_idx,
                            end_idx: *idx,
                            max_font_size: cursor.line_max_fs,
                            has_line_break: false,
                        };
                        cursor.line_start_idx = *idx;
                        cursor.lw = 0;
                        cursor.line_condense_budget = 0;
                        cursor.line_max_fs = *max_font_size;
                        result
                    };
                    cursor.is_first_line = false;
                    cursor.last_break_token_idx = None;
                    cursor.lw = tabs.next_hwp(
                        cursor.lw,
                        cursor.is_first_line,
                        cursor
                            .tab_grid_origin_px
                            .map(|origin| origin + (-indent_px).max(0.0)),
                    );
                    cursor.token_index += 1;
                    cursor.emitted_any = true;
                    return Some(FilledInterval {
                        line: result,
                        termination: FillTermination::IntervalFull,
                    });
                }

                cursor.last_break_token_idx = Some(ti);
                cursor.last_break_char_idx = *idx;
                cursor.width_at_last_break = cursor.lw;
                cursor.condense_budget_at_last_break = cursor.line_condense_budget;
                cursor.fs_at_last_break = cursor.line_max_fs;
                cursor.lw = next_tab_hwp;
                cursor.token_index += 1;
            }
            BreakToken::Space {
                idx,
                width,
                condense_base,
                max_font_size,
                inline_width,
            } => {
                let previous_line_max_fs = cursor.line_max_fs;
                if *max_font_size > cursor.line_max_fs {
                    cursor.line_max_fs = *max_font_size;
                }
                let space_hwp = to_hwp(*width);
                // [#7418] 줄 맨 앞 공백은 condense 로 줄지 않는다.
                let leading = space_is_line_leading(text_chars, cursor.line_start_idx, *idx);
                let space_budget = if leading {
                    0
                } else {
                    condense_space_budget(to_hwp(*condense_base), condense_min_space)
                };
                // 공백 최소값은 낱말을 더 담으려고 쓴다. 거듭 친 공백은 줄이지 않은 폭으로 줄 끝을
                // 넘는지 보고, 넘친 뒤 남은 공백은 다음 줄 앞에 둔다(문서 이슈 #520 2쪽, 공백
                // 최소값 25%: 낱말 사이 공백 6~9칸 가운데 자연 폭에 드는 만큼만 앞줄에 건다).
                // 공백을 모두 줄여 다음 낱말까지 담을 수 있으면 종전처럼 그 낱말을 앞줄에 둔다
                // (`86712_regulatory_analysis.hwp` 25쪽 `위하여  월`, 한글 2024 인쇄본).
                let repeated = !leading
                    && *inline_width == 0.0
                    && text_chars.get(*idx) == Some(&' ')
                    && text_chars.get(*idx - 1) == Some(&' ')
                    && !word_after_spaces_fits(
                        &tokens[ti..],
                        cursor.lw,
                        cursor.line_condense_budget,
                        condense_min_space,
                        |current, token, budget| {
                            fits_physical_line(
                                current,
                                token,
                                budget,
                                eff_w(cursor.is_first_line),
                                None,
                            )
                        },
                    );
                if let Some(cut) = overflowing_space_cut(
                    cursor.line_start_idx,
                    *idx,
                    cursor.lw + space_hwp,
                    if repeated {
                        0
                    } else {
                        whole_space_savings_hwp(cursor.line_condense_budget + space_budget)
                    },
                    eff_w(cursor.is_first_line),
                    (*inline_width > 0.0).then(|| {
                        (
                            cursor.lw + to_hwp(*inline_width),
                            whole_space_savings_hwp(cursor.line_condense_budget),
                        )
                    }),
                )
                .filter(|_| {
                    !first_interword_separator(tokens, ti, text_chars, cursor.line_start_idx)
                }) {
                    let mut cut = cut;
                    let mut hung_extra = 0usize;
                    let absorbed = cut > *idx;
                    // [#8639] 넘친 공백이 낱말 바로 뒤의 첫 공백이면 다음 공백 하나도 줄 끝에
                    // 함께 건다. 한/글 2020·2024 저장 줄(`issue8639/trailing_space_overflow_synthetic`):
                    // 글자가 상자 안에 겨우 들고 첫 공백부터 넘치면 공백 2 → 1줄, 공백 3 → 셋째
                    // 공백에서 새 줄, 공백 2 + 글 → 글에서 새 줄. 첫 공백이 상자 안에 들고 둘째가
                    // 넘치는 #7418 경계(42자 + 공백 2·3)는 넘친 공백 앞이 공백이라 바뀌지 않는다.
                    let word_attached = absorbed
                        && *idx > cursor.line_start_idx
                        && text_chars.get(*idx - 1).is_some_and(|c| !c.is_whitespace());
                    if word_attached {
                        if let Some(BreakToken::Space {
                            idx: next_idx,
                            max_font_size: next_fs,
                            ..
                        }) = tokens.get(ti + 1)
                        {
                            if *next_idx == *idx + 1 {
                                if *next_fs > cursor.line_max_fs {
                                    cursor.line_max_fs = *next_fs;
                                }
                                cut = *next_idx + 1;
                                hung_extra = 1;
                            }
                        }
                    }
                    // [#7418] 줄 끝에 건 공백이 문단의 마지막 글자면 문단이 여기서 끝난다 —
                    // 종전에는 글자 없는 빈 행을 하나 더 게시했다. 한/글은 넘친 공백 **하나**만
                    // 줄 끝에 걸고 그 뒤 공백은 새 줄로 넘긴다(42자+공백 2 → 1줄, 공백 3 → 2줄;
                    // `trailing_space_synthetic`). 그래서 뒤에 공백이 더 남은 경우는 종전대로 끊는다.
                    if absorbed && ti + 1 + hung_extra == tokens.len() {
                        cursor.finished = true;
                        cursor.emitted_any = true;
                        cursor.token_index = tokens.len();
                        return Some(FilledInterval {
                            line: LineBreakResult {
                                start_idx: cursor.line_start_idx,
                                end_idx: cut,
                                max_font_size: cursor.line_max_fs,
                                has_line_break: false,
                            },
                            termination: FillTermination::ParagraphEnd,
                        });
                    }
                    let line = LineBreakResult {
                        start_idx: cursor.line_start_idx,
                        end_idx: cut,
                        max_font_size: if absorbed {
                            cursor.line_max_fs
                        } else {
                            previous_line_max_fs
                        },
                        has_line_break: false,
                    };
                    cursor.line_start_idx = cut;
                    cursor.lw = if absorbed { 0 } else { space_hwp };
                    // 넘어간 공백은 새 줄의 맨 앞 공백이다.
                    cursor.line_condense_budget = 0;
                    cursor.line_max_fs = if absorbed { 0.0 } else { *max_font_size };
                    cursor.is_first_line = false;
                    cursor.last_break_token_idx = None;
                    cursor.word_gap_natural_hwp = None;
                    cursor.token_index += 1 + hung_extra;
                    cursor.emitted_any = true;
                    // The terminal separator was consumed by this row. The
                    // cursor is at paragraph end, not at a new empty line.
                    // An authored final LineBreak follows its separate path.
                    let at_end = absorbed && cursor.token_index == tokens.len();
                    cursor.finished = at_end;
                    return Some(FilledInterval {
                        line,
                        termination: if at_end {
                            FillTermination::ParagraphEnd
                        } else {
                            FillTermination::IntervalFull
                        },
                    });
                }
                cursor.last_break_token_idx = Some(ti);
                cursor.last_break_char_idx = *idx;
                cursor.width_at_last_break = cursor.lw;
                cursor.condense_budget_at_last_break = cursor.line_condense_budget;
                cursor.fs_at_last_break = cursor.line_max_fs;
                if cursor.word_gap_natural_hwp.is_none() && !leading {
                    cursor.word_gap_natural_hwp = Some(cursor.lw);
                }
                cursor.lw += space_hwp;
                cursor.line_condense_budget += space_budget;
                cursor.token_index += 1;
            }
            BreakToken::Text {
                start_idx,
                end_idx,
                base_width,
                max_font_size,
                base_char_widths,
                ..
            } => {
                // [#7418] 바로 앞이 이 줄의 공백이었으면 이 토큰이 새 낱말을 시작한다.
                let new_word_natural = cursor
                    .word_gap_natural_hwp
                    .take()
                    .filter(|_| *start_idx > cursor.line_start_idx);
                if let Some(next_char_idx) = cursor.fallback_char_idx {
                    debug_assert!(*start_idx <= next_char_idx && next_char_idx <= *end_idx);
                    let mut ci = next_char_idx;
                    while ci < *end_idx {
                        let rel_idx = ci - *start_idx;
                        let char_w = base_char_widths
                            .get(rel_idx)
                            // 한 글자 토큰의 폭은 이미 같은 글리프·속성으로 측정됐다.
                            // 빈 세부 배열을 반각 추정으로 바꾸면 앞선 fit 거절을
                            // 뒤집어 넓은 기호나 보충 평면 문자를 넘치는 줄에 남긴다.
                            .copied()
                            .or_else(|| (*end_idx == *start_idx + 1).then_some(*base_width))
                            .map(to_hwp)
                            .unwrap_or_else(|| {
                                let ch = text_chars[ci];
                                let char_w_px = if is_cjk_char(ch) {
                                    cursor.line_max_fs.max(12.0)
                                } else {
                                    cursor.line_max_fs.max(12.0) * 0.5
                                };
                                to_hwp(char_w_px)
                            });
                        let current_width = eff_w(cursor.is_first_line);
                        let advance = char_w + leading_gap(gaps, ci, cursor.line_start_idx);
                        let candidate_base = cursor.lw + advance;
                        let candidate_width = if let Some(session) = kerning.as_deref_mut() {
                            candidate_base
                                + to_hwp(
                                    session
                                        .boundary_pair_adjustment(cursor.line_start_idx, ci + 1)?,
                                )
                        } else {
                            candidate_base
                        };
                        if candidate_width > current_width && ci > cursor.line_start_idx {
                            let result = LineBreakResult {
                                start_idx: cursor.line_start_idx,
                                end_idx: ci,
                                max_font_size: cursor.line_max_fs,
                                has_line_break: false,
                            };
                            cursor.line_start_idx = ci;
                            cursor.lw = char_w;
                            cursor.is_first_line = false;
                            cursor.fallback_char_idx = Some(ci + 1);
                            cursor.emitted_any = true;
                            return Some(FilledInterval {
                                line: result,
                                termination: FillTermination::IntervalFull,
                            });
                        }
                        cursor.lw += advance;
                        ci += 1;
                    }
                    cursor.fallback_char_idx = None;
                    cursor.token_index += 1;
                    continue;
                }

                if break_before_text_token(
                    text_chars,
                    *start_idx,
                    cursor.line_start_idx,
                    korean_break_unit,
                ) || symbol_boundary_break(
                    text_chars,
                    *start_idx,
                    cursor.line_start_idx,
                    korean_break_unit,
                ) {
                    cursor.last_break_token_idx = Some(ti - 1);
                    cursor.last_break_char_idx = *start_idx;
                    cursor.width_at_last_break = cursor.lw;
                    cursor.condense_budget_at_last_break = cursor.line_condense_budget;
                    cursor.fs_at_last_break = cursor.line_max_fs;
                }
                if *max_font_size > cursor.line_max_fs {
                    cursor.line_max_fs = *max_font_size;
                }

                let gap = leading_gap(gaps, *start_idx, cursor.line_start_idx);
                let w_hwp = to_hwp(*base_width) + gap;
                let effective_width = eff_w(cursor.is_first_line);
                // 전진폭은 유지하며 일반 자동 줄 경계 비교에서만 후보의 끝 자간을 뺀다.
                // 작성된 줄바꿈 또는 문단 끝의 압축 자간은 전진폭으로 판정한다.
                // 음수 자간을 되돌리면 이미 상자 안에 담긴 마지막 글자만 다음 줄로
                // 밀리고 작성된 줄바꿈 앞에 빈약한 추가 줄이 생긴다. 실제 전진폭
                // 초과와 일반 자동 줄바꿈의 마지막 자간 판정은 그대로 검사한다.
                // 문단 끝 공백은 마지막 가시 글자의 압축 자간 계약을 바꾸지 않는다.
                // 공백의 실제 이월·보존은 Space 분기가 결정한다. 개체가 차지한 공백과
                // 탭은 건너뛰지 않아 뒤의 실제 배치 소유를 잃지 않는다.
                let at_written_line_end = tokens[ti + 1..]
                    .iter()
                    .find(|token| {
                        !matches!(token, BreakToken::Space { inline_width, .. } if *inline_width == 0.0)
                    })
                    .is_none_or(|token| matches!(token, BreakToken::LineBreak { .. }));
                let terminal_tracking = at_written_line_end
                    && fit_test_letter_spacing_trim_hwp(letter_spacing_px, *end_idx) < 0;
                let w_hwp_fit = if terminal_tracking
                    && !cursor.fit_terminal_ink
                    && cursor.lw + w_hwp
                        <= effective_width + line_break_tolerance_hwp(effective_width)
                {
                    FitWidthHwp(w_hwp)
                } else {
                    FitWidthHwp::trimmed(w_hwp, letter_spacing_px, *end_idx)
                };
                let pair_adjustment_hwp = if let Some(session) = kerning.as_deref_mut() {
                    to_hwp(session.boundary_pair_adjustment(cursor.line_start_idx, *end_idx)?)
                } else {
                    0
                };
                let token_fits = fits_physical_line(
                    cursor.lw,
                    w_hwp_fit.with_pair_adjustment(pair_adjustment_hwp),
                    cursor.line_condense_budget,
                    effective_width,
                    new_word_natural,
                );

                // 단일 문자 CJK/한글 토큰의 줄바꿈 가능 지점 처리
                // 이 글자를 포함한 후 break point 갱신 (end_idx 사용)
                // → 초과 시 이 글자까지 L0에 포함하고 다음 토큰부터 다음 줄
                //
                // **One predicate governs.** This used to ask its own question —
                // the condensed width against the box, without
                // `condense_pull_allowed` — so a glyph the fit test refused could
                // still be registered as a legal line end, and the emitted row
                // runs to the registered point, which put the refused glyph on
                // the line anyway. Measured on `76076_regulatory_analysis` p81
                // (`직접비용 근거설명`, box 36572 HWPUNIT): the fit test refuses
                // at pen 35566 + 1400 = 36966 > 36572, while the recorder
                // admitted the same glyph on 36966 − 980 = 35708 ≤ 36587. Sharing
                // `text_token_fits_line_hwp` makes all six rows of that cell
                // character-identical to the HWP 2024 PDF.
                if token_fits
                    && can_break_after_text_token(
                        &text_chars[*start_idx..*end_idx],
                        korean_break_unit,
                    )
                {
                    // 글자 모드의 후행 금칙 흡수분도 같은 "줄 끝 자리"로 본다.
                    //
                    // 한컴은 줄 끝 금칙 문자를 상자 밖에 매달지 않고 **그 줄 안에** 넣는다
                    // (실측: 정렬줄 중 금칙으로 끝나는 21줄 전부가 상자 안, 줄머리 금칙 0건).
                    // 종전 `== 1` 가드는 흡수가 만든 2글자 묶음(`력·`)을 폭 판정에 통과하고도
                    // 줄 끝 후보에서 배제해, 줄이 묶음 **앞** 한 글자로 되감겼다 — 원본이
                    // `…상호 협력·` 로 끝내는 자리에서 우리는 `…상호 협` 으로 끝나 두 글자를 잃었다.
                    cursor.last_break_token_idx = Some(ti);
                    cursor.last_break_char_idx = *end_idx; // 이 글자 다음 (이 글자 포함)
                    cursor.width_at_last_break = cursor.lw + w_hwp; // 이 글자 폭 포함
                    cursor.condense_budget_at_last_break = cursor.line_condense_budget;
                    cursor.fs_at_last_break = cursor.line_max_fs;
                }
                if !token_fits {
                    if *start_idx > cursor.line_start_idx {
                        if let Some(break_token_idx) = cursor.last_break_token_idx {
                            let detached_tail = forbidden_tail_before_oversized_run(
                                tokens,
                                text_chars,
                                break_token_idx,
                                cursor.line_start_idx,
                                eff_w(false),
                            );
                            if let Some(tail) = detached_tail {
                                cursor.last_break_char_idx = tail;
                            }
                            let result = LineBreakResult {
                                start_idx: cursor.line_start_idx,
                                end_idx: cursor.last_break_char_idx,
                                max_font_size: cursor.fs_at_last_break,
                                has_line_break: false,
                            };
                            let mut next_start = cursor.last_break_char_idx;
                            while next_start < text_chars.len() && text_chars[next_start] == ' ' {
                                next_start += 1;
                            }
                            cursor.line_start_idx = next_start;
                            cursor.lw = recalc_width_hwp(tokens, ti, next_start, gaps);
                            // 이전 줄에서 후보 앞에 있던 글자가 이월되지 않으면 그 간격도 제거한다.
                            let moved_gap = leading_gap(gaps, *start_idx, next_start);
                            let w_hwp = w_hwp - gap + moved_gap;
                            let w_hwp_fit = FitWidthHwp(w_hwp_fit.0 - gap + moved_gap);
                            cursor.line_condense_budget =
                                recalc_condense_budget(tokens, ti, next_start, condense_min_space);
                            cursor.line_max_fs = *max_font_size;
                            cursor.is_first_line = false;
                            cursor.last_break_token_idx = None;

                            // 되감은 토큰은 첫 줄 폭으로만 재 본 것이다. 내어쓰기로 다음 줄이
                            // 더 좁아 넘치면 끊는 자리 뒤 토큰부터 그 줄 폭으로 다시 채운다.
                            if detached_tail.is_some() || cursor.lw > eff_w(false) {
                                cursor.token_index = first_token_at_or_after(tokens, next_start);
                                cursor.lw = 0;
                                cursor.line_condense_budget = 0;
                                if let Some(BreakToken::Text { start_idx, .. }) =
                                    tokens.get(cursor.token_index)
                                {
                                    if next_start > *start_idx {
                                        cursor.fallback_char_idx = Some(next_start);
                                    }
                                }
                                cursor.emitted_any = true;
                                return Some(FilledInterval {
                                    line: result,
                                    termination: FillTermination::IntervalFull,
                                });
                            }

                            // 현재 단일 CJK/한글 토큰 자체가 break point였던 기존 경로는
                            // 이미 위 결과에 포함됐으므로 동작을 바꾸지 않는다.
                            if break_token_idx == ti {
                                cursor.lw += w_hwp;
                                cursor.token_index += 1;
                                cursor.emitted_any = true;
                                return Some(FilledInterval {
                                    line: result,
                                    termination: FillTermination::IntervalFull,
                                });
                            }

                            // [#3822] 이전 break 뒤로 옮긴 현재 토큰이 새 줄에도
                            // 들어가는지 다시 확인한다. 종전에는 토큰 전체 폭을 무조건
                            // 더하고 continue하여, 긴 영문·숫자 토큰의 글자 단위 fallback을
                            // 건너뛰었다.
                            // [#5678] 주 판정과 같은 피연산자(`w_hwp_fit`)를 쓴다. 종전에는
                            // 이 자리만 `w_hwp` 를 넘겨, 같은 토큰이 한 반복 안에서 두 방식으로
                            // 측정됐다 — 자간이 0 이 아닌 문단에서만 갈리므로 어떤 테스트도
                            // 이 차이를 잡지 못했다. 펜은 여기서도 전체 폭을 그대로 전진한다.
                            if fits_physical_line(
                                cursor.lw,
                                w_hwp_fit.with_pair_adjustment(
                                    if let Some(session) = kerning.as_deref_mut() {
                                        to_hwp(session.boundary_pair_adjustment(
                                            cursor.line_start_idx,
                                            *end_idx,
                                        )?)
                                    } else {
                                        0
                                    },
                                ),
                                cursor.line_condense_budget,
                                eff_w(false),
                                new_word_natural_before_hwp(
                                    tokens,
                                    ti,
                                    cursor.line_start_idx,
                                    gaps,
                                ),
                            ) {
                                cursor.lw += w_hwp;
                                cursor.token_index += 1;
                                cursor.emitted_any = true;
                                return Some(FilledInterval {
                                    line: result,
                                    termination: FillTermination::IntervalFull,
                                });
                            }

                            cursor.line_condense_budget = 0;
                            cursor.last_break_token_idx = None;
                            cursor.fallback_char_idx = Some(*start_idx);
                            cursor.emitted_any = true;
                            return Some(FilledInterval {
                                line: result,
                                termination: FillTermination::IntervalFull,
                            });
                        }
                    }

                    // 토큰에 저장된 개별 글자 폭을 HWPUNIT로 변환
                    cursor.line_condense_budget = 0;
                    cursor.last_break_token_idx = None;
                    cursor.fallback_char_idx = Some(*start_idx);
                    continue;
                }

                cursor.lw += w_hwp;
                cursor.token_index += 1;
            }
        }
    }
}

/// Frozen scalar implementation used only to prove cursor equivalence.
#[cfg(test)]
fn fill_lines_before_cursor(
    tokens: &[BreakToken],
    text_chars: &[char],
    available_width_px: f64,
    indent_px: f64,
    default_tab_width: f64,
    korean_break_unit: u8,
    condense_min_space: u8,
    initial_start_idx: usize,
    initial_is_first_line: bool,
) -> Vec<LineBreakResult> {
    if tokens.is_empty() {
        return vec![LineBreakResult {
            start_idx: initial_start_idx,
            end_idx: initial_start_idx,
            max_font_size: 0.0,
            has_line_break: false,
        }];
    }

    let tab_w_hwp = to_hwp(if default_tab_width > 0.0 {
        default_tab_width
    } else {
        48.0
    });
    let tab_w_px = if default_tab_width > 0.0 {
        default_tab_width
    } else {
        48.0
    };
    let mut results = Vec::new();
    let mut line_start_idx = initial_start_idx;
    let mut lw = 0i32; // HWPUNIT 정수 누적
    let mut line_condense_budget = 0i64;
    let mut line_max_fs = 0.0f64;
    let mut is_first_line = initial_is_first_line;

    let mut last_break_token_idx: Option<usize> = None;
    let mut last_break_char_idx: usize = 0;
    let mut width_at_last_break = 0i32;
    let mut condense_budget_at_last_break = 0i64;
    let mut fs_at_last_break = 0.0f64;

    let eff_w = |first: bool| -> i32 {
        if indent_px > 0.0 {
            if first {
                to_hwp((available_width_px - indent_px).max(1.0))
            } else {
                to_hwp(available_width_px)
            }
        } else if indent_px < 0.0 {
            if first {
                to_hwp(available_width_px)
            } else {
                to_hwp((available_width_px + indent_px).max(1.0))
            }
        } else {
            to_hwp(available_width_px)
        }
    };

    for (ti, token) in tokens.iter().enumerate() {
        match token {
            BreakToken::DiscretionaryHyphen {
                idx,
                width,
                max_font_size,
            } => {
                line_max_fs = line_max_fs.max(*max_font_size);
                if *idx > line_start_idx
                    && condensed_line_width_hwp(
                        lw + to_hwp(*width),
                        whole_space_savings_hwp(line_condense_budget),
                    ) <= eff_w(is_first_line)
                {
                    last_break_token_idx = Some(ti);
                    last_break_char_idx = *idx + 1;
                    width_at_last_break = lw;
                    condense_budget_at_last_break = line_condense_budget;
                    fs_at_last_break = line_max_fs;
                }
            }
            BreakToken::LineBreak { idx } => {
                results.push(LineBreakResult {
                    start_idx: line_start_idx,
                    end_idx: *idx + 1,
                    max_font_size: line_max_fs,
                    has_line_break: true,
                });
                line_start_idx = *idx + 1;
                lw = 0;
                line_condense_budget = 0;
                line_max_fs = 0.0;
                is_first_line = false;
                last_break_token_idx = None;
            }
            BreakToken::Tab {
                idx, max_font_size, ..
            } => {
                // 탭 계산은 px로 수행 후 HWPUNIT 변환 (정밀도 유지)
                let lw_px = lw as f64 / 75.0;
                let next_tab_px = ((lw_px / tab_w_px).floor() + 1.0) * tab_w_px;
                let next_tab_hwp = to_hwp(next_tab_px);
                if *max_font_size > line_max_fs {
                    line_max_fs = *max_font_size;
                }

                if next_tab_hwp > eff_w(is_first_line) && line_start_idx < *idx {
                    if let Some(_) = last_break_token_idx {
                        results.push(LineBreakResult {
                            start_idx: line_start_idx,
                            end_idx: last_break_char_idx,
                            max_font_size: fs_at_last_break,
                            has_line_break: false,
                        });
                        line_start_idx = last_break_char_idx;
                        lw = lw - width_at_last_break;
                        line_condense_budget -= condense_budget_at_last_break;
                    } else {
                        results.push(LineBreakResult {
                            start_idx: line_start_idx,
                            end_idx: *idx,
                            max_font_size: line_max_fs,
                            has_line_break: false,
                        });
                        line_start_idx = *idx;
                        lw = 0;
                        line_condense_budget = 0;
                        line_max_fs = *max_font_size;
                    }
                    is_first_line = false;
                    last_break_token_idx = None;
                    let lw_px2 = lw as f64 / 75.0;
                    let next_tab2 = ((lw_px2 / tab_w_px).floor() + 1.0) * tab_w_px;
                    lw = to_hwp(next_tab2);
                } else {
                    last_break_token_idx = Some(ti);
                    last_break_char_idx = *idx;
                    width_at_last_break = lw;
                    condense_budget_at_last_break = line_condense_budget;
                    fs_at_last_break = line_max_fs;
                    lw = next_tab_hwp;
                }
            }
            BreakToken::Space {
                idx,
                width,
                condense_base,
                max_font_size,
                ..
            } => {
                if *max_font_size > line_max_fs {
                    line_max_fs = *max_font_size;
                }
                last_break_token_idx = Some(ti);
                last_break_char_idx = *idx;
                width_at_last_break = lw;
                condense_budget_at_last_break = line_condense_budget;
                fs_at_last_break = line_max_fs;
                let space_hwp = to_hwp(*width);
                lw += space_hwp;
                if !space_is_line_leading(text_chars, line_start_idx, *idx) {
                    line_condense_budget +=
                        condense_space_budget(to_hwp(*condense_base), condense_min_space);
                }
            }
            BreakToken::Text {
                start_idx,
                end_idx,
                width,
                max_font_size,
                ref char_widths,
                ..
            } => {
                if break_before_text_token(
                    text_chars,
                    *start_idx,
                    line_start_idx,
                    korean_break_unit,
                ) || symbol_boundary_break(
                    text_chars,
                    *start_idx,
                    line_start_idx,
                    korean_break_unit,
                ) {
                    last_break_token_idx = Some(ti - 1);
                    last_break_char_idx = *start_idx;
                    width_at_last_break = lw;
                    condense_budget_at_last_break = line_condense_budget;
                    fs_at_last_break = line_max_fs;
                }
                if *max_font_size > line_max_fs {
                    line_max_fs = *max_font_size;
                }

                let w_hwp = to_hwp(*width);

                // 단일 문자 CJK/한글 토큰의 줄바꿈 가능 지점 처리
                // 이 글자를 포함한 후 break point 갱신 (end_idx 사용)
                // → 초과 시 이 글자까지 L0에 포함하고 다음 토큰부터 다음 줄
                let effective_width = eff_w(is_first_line);
                let new_word_natural = new_word_natural_before_hwp(tokens, ti, line_start_idx, &[]);
                let token_fits = text_token_fits_line_hwp(
                    lw,
                    FitWidthHwp(w_hwp),
                    line_condense_budget,
                    effective_width,
                    new_word_natural,
                );
                // Same single predicate as the live fill — see the note there.
                // 위 `fill_one_interval` 과 같은 계약(흡수 묶음도 줄 끝 후보).
                if token_fits
                    && can_break_after_text_token(
                        &text_chars[*start_idx..*end_idx],
                        korean_break_unit,
                    )
                {
                    last_break_token_idx = Some(ti);
                    last_break_char_idx = *end_idx; // 이 글자 다음 (이 글자 포함)
                    width_at_last_break = lw + w_hwp; // 이 글자 폭 포함
                    condense_budget_at_last_break = line_condense_budget;
                    fs_at_last_break = line_max_fs;
                }
                if !text_token_fits_line_hwp(
                    lw,
                    FitWidthHwp(w_hwp),
                    line_condense_budget,
                    effective_width,
                    new_word_natural,
                ) {
                    if *start_idx > line_start_idx {
                        if let Some(break_token_idx) = last_break_token_idx {
                            results.push(LineBreakResult {
                                start_idx: line_start_idx,
                                end_idx: last_break_char_idx,
                                max_font_size: fs_at_last_break,
                                has_line_break: false,
                            });
                            let mut next_start = last_break_char_idx;
                            while next_start < text_chars.len() && text_chars[next_start] == ' ' {
                                next_start += 1;
                            }
                            line_start_idx = next_start;
                            lw = recalc_width_hwp(tokens, ti, next_start, &[]);
                            line_condense_budget =
                                recalc_condense_budget(tokens, ti, next_start, condense_min_space);
                            line_max_fs = *max_font_size;
                            is_first_line = false;
                            last_break_token_idx = None;

                            // 현재 단일 CJK/한글 토큰 자체가 break point였던 기존 경로는
                            // 이미 위 결과에 포함됐으므로 동작을 바꾸지 않는다.
                            if break_token_idx == ti {
                                lw += w_hwp;
                                continue;
                            }

                            // [#3822] 이전 break 뒤로 옮긴 현재 토큰이 새 줄에도
                            // 들어가는지 다시 확인한다. 종전에는 토큰 전체 폭을 무조건
                            // 더하고 continue하여, 긴 영문·숫자 토큰의 글자 단위 fallback을
                            // 건너뛰었다.
                            if text_token_fits_line_hwp(
                                lw,
                                FitWidthHwp(w_hwp),
                                line_condense_budget,
                                eff_w(false),
                                new_word_natural_before_hwp(tokens, ti, line_start_idx, &[]),
                            ) {
                                lw += w_hwp;
                                continue;
                            }
                        }
                    }
                    // 토큰에 저장된 개별 글자 폭을 HWPUNIT로 변환
                    let cw_hwp: Vec<i32> = char_widths.iter().map(|w| to_hwp(*w)).collect();
                    let (results_part, remaining_w, remaining_fs) = char_level_break_hwp(
                        text_chars,
                        *start_idx,
                        *end_idx,
                        &mut line_start_idx,
                        lw,
                        line_max_fs,
                        eff_w(is_first_line),
                        eff_w(false),
                        is_first_line,
                        &cw_hwp,
                    );
                    for r in results_part {
                        results.push(r);
                        is_first_line = false;
                    }
                    lw = remaining_w;
                    line_condense_budget = 0;
                    line_max_fs = remaining_fs;
                    last_break_token_idx = None;
                    continue;
                } else {
                    lw += w_hwp;
                }
            }
        }
    }

    let last_end = tokens
        .last()
        .map(|t| match t {
            BreakToken::Text { end_idx, .. } => *end_idx,
            BreakToken::DiscretionaryHyphen { idx, .. }
            | BreakToken::Space { idx, .. }
            | BreakToken::Tab { idx, .. }
            | BreakToken::LineBreak { idx } => *idx + 1,
        })
        .unwrap_or(text_chars.len());

    if line_start_idx <= last_end {
        results.push(LineBreakResult {
            start_idx: line_start_idx,
            end_idx: last_end,
            max_font_size: line_max_fs,
            has_line_break: false,
        });
    }

    if results.is_empty() {
        results.push(LineBreakResult {
            start_idx: initial_start_idx,
            end_idx: text_chars.len(),
            max_font_size: 0.0,
            has_line_break: false,
        });
    }

    results
}

/// 줄 바꿈 지점 이후 토큰의 누적 폭 재계산 (HWPUNIT)
fn recalc_width_hwp(
    tokens: &[BreakToken],
    current_token_idx: usize,
    new_line_start: usize,
    gaps: &[i32],
) -> i32 {
    let mut w = 0i32;
    for t in &tokens[..current_token_idx] {
        match t {
            BreakToken::Text {
                start_idx,
                base_width,
                ..
            } if *start_idx >= new_line_start => {
                w += to_hwp(*base_width) + leading_gap(gaps, *start_idx, new_line_start);
            }
            BreakToken::Space { idx, width, .. } if *idx >= new_line_start => {
                w += to_hwp(*width);
            }
            _ => {}
        }
    }
    w
}

/// 이월된 줄의 공백 압축 예산을 다시 모은다 (HWPUNIT의 100분의 1).
fn recalc_condense_budget(
    tokens: &[BreakToken],
    current_token_idx: usize,
    new_line_start: usize,
    condense_min_space: u8,
) -> i64 {
    let mut budget = 0i64;
    // [#7418] 줄 맨 앞 공백(첫 글자 토큰 앞)은 줄지 않는다.
    let mut line_has_text = false;
    for t in &tokens[..current_token_idx] {
        match t {
            BreakToken::Space {
                idx, condense_base, ..
            } if *idx >= new_line_start && line_has_text => {
                budget += condense_space_budget(to_hwp(*condense_base), condense_min_space);
            }
            BreakToken::Text { start_idx, .. } if *start_idx >= new_line_start => {
                line_has_text = true;
            }
            _ => {}
        }
    }
    budget
}

/// 뒤 ASCII 낱말이 한 줄을 넘을 때 끊는 자리 토큰 끝의 줄머리 금칙 묶음 앞에서 줄을 끝낼
/// 글자 위치.
///
/// 줄머리 금칙 문자는 평소 앞 글자에 붙는다. 한컴 engine 2020 Print에서 `카.a`·`카.)`·
/// `카.)***` 는 앞 글자와 함께 다음 줄로 가지만, 뒤의 ASCII 낱말이 한 줄을 넘으면
/// 금칙 묶음이 그 낱말 쪽으로 떨어진다(`나` / `.****…`, `한다.111…` #2214).
/// 앞 글자가 줄 첫 글자가 아니면 그 앞 글자도 금칙 묶음과 함께 다음 줄로 가고, 다음 줄에서
/// 홀로 남는다 — 낱말 단위 `가나다만,***…` 는 `가나다` / `만` / `,***…`, 글자 단위
/// `가나다라나.***…` 는 `가나다라` / `나` / `.***…` 다(#8950). 앞 글자가 줄 첫 글자이면
/// 금칙 묶음 앞에서 끝낸다. 뒤 낱말이 한 줄 폭 안이면 `None` 이다.
fn forbidden_tail_before_oversized_run(
    tokens: &[BreakToken],
    text_chars: &[char],
    break_token_idx: usize,
    line_start_idx: usize,
    line_width_hwp: i32,
) -> Option<usize> {
    let BreakToken::Text {
        start_idx, end_idx, ..
    } = tokens.get(break_token_idx)?
    else {
        return None;
    };
    let mut tail = *end_idx;
    while tail > *start_idx + 1 && is_line_start_forbidden(text_chars[tail - 1]) {
        tail -= 1;
    }
    if tail == *end_idx {
        return None;
    }
    let mut run_width_hwp = 0;
    for token in &tokens[break_token_idx + 1..] {
        let BreakToken::Text {
            start_idx,
            end_idx,
            base_width,
            ..
        } = token
        else {
            break;
        };
        if !text_chars[*start_idx..*end_idx]
            .iter()
            .all(char::is_ascii_graphic)
        {
            break;
        }
        run_width_hwp += to_hwp(*base_width);
    }
    if run_width_hwp <= line_width_hwp {
        return None;
    }
    let head = tail - 1;
    Some(if head > line_start_idx { head } else { tail })
}

/// `boundary` 를 끝내지 않은 첫 토큰의 위치.
fn first_token_at_or_after(tokens: &[BreakToken], boundary: usize) -> usize {
    tokens.partition_point(|token| match token {
        BreakToken::Text { end_idx, .. } => *end_idx <= boundary,
        BreakToken::DiscretionaryHyphen { idx, .. }
        | BreakToken::Space { idx, .. }
        | BreakToken::Tab { idx, .. }
        | BreakToken::LineBreak { idx } => *idx < boundary,
    })
}

/// 긴 단어 폴백: 글자 단위 분할 (HWPUNIT)
/// char_widths_hwp: 토큰 내 각 글자의 HWPUNIT 폭 (None이면 휴리스틱)
#[cfg(test)]
fn char_level_break_hwp(
    text_chars: &[char],
    token_start: usize,
    token_end: usize,
    line_start_idx: &mut usize,
    mut lw: i32,
    line_max_fs: f64,
    first_line_w: i32,
    normal_w: i32,
    mut is_first_line: bool,
    char_widths_hwp: &[i32], // 토큰 내 글자별 HWPUNIT 폭
) -> (Vec<LineBreakResult>, i32, f64) {
    let mut results = Vec::new();
    let mut current_w = if is_first_line {
        first_line_w
    } else {
        normal_w
    };

    for ci in token_start..token_end {
        let rel_idx = ci - token_start;
        let char_w = if rel_idx < char_widths_hwp.len() {
            char_widths_hwp[rel_idx]
        } else {
            let ch = text_chars[ci];
            let char_w_px = if is_cjk_char(ch) {
                line_max_fs.max(12.0)
            } else {
                line_max_fs.max(12.0) * 0.5
            };
            to_hwp(char_w_px)
        };

        if lw + char_w > current_w && ci > *line_start_idx {
            results.push(LineBreakResult {
                start_idx: *line_start_idx,
                end_idx: ci,
                max_font_size: line_max_fs,
                has_line_break: false,
            });
            *line_start_idx = ci;
            lw = char_w;
            is_first_line = false;
            current_w = normal_w;
        } else {
            lw += char_w;
        }
    }

    (results, lw, line_max_fs)
}

/// 문단이 참조하는 글자모양 중 가장 큰 글꼴 크기(px). 글자모양이 없으면 None.
///
/// 글자가 없는 문단(글자처럼 취급되는 표·그림만 든 문단)은 줄에 글자 폭이 없어 `max_font_size` 가
/// 0 으로 떨어지고, 그러면 줄간격 기준이 12px 하드코딩으로 내려간다. 한컴은 그 문단의
/// 글자모양 높이를 그대로 줄간격 기준으로 쓴다(실측: 14pt 문단 표 줄 spacing 912 HU, 12px 폴백은 585).
fn paragraph_font_size_px(para: &Paragraph, styles: &ResolvedStyleSet) -> Option<f64> {
    let largest = para
        .char_shapes
        .iter()
        .filter_map(|cs| styles.char_styles.get(cs.char_shape_id as usize))
        .map(|style| style.font_size)
        .filter(|fs| *fs > 0.0)
        .fold(None, |acc: Option<f64>, fs| {
            Some(acc.map_or(fs, |a| a.max(fs)))
        });
    if largest.is_none() && explicit_zero_size_paragraph(para, styles) {
        return Some(0.0);
    }
    largest
}

/// 문단의 글자 모양이 모두 명시적 크기 0 인지 본다.
///
/// 한컴은 크기 0 글자만 든 문단의 글자 높이를 0 으로 잡는다. 비율 줄간격이면 줄 높이가 0 이 되고
/// (100·160·300% 모두 앞뒤 문단 간격 변화 0), 고정·최소 줄간격은 그 값, 여백 줄간격은 여백만
/// 남는다. 대체 크기(12px)는 크기를 알 수 없는 문단에만 쓴다.
fn explicit_zero_size_paragraph(para: &Paragraph, styles: &ResolvedStyleSet) -> bool {
    !para.char_shapes.is_empty()
        && para.char_shapes.iter().all(|cs| {
            styles
                .char_styles
                .get(cs.char_shape_id as usize)
                .is_some_and(|style| style.font_size == 0.0)
        })
}

/// [#8582] 호환 대상이 MS 워드인 문서에서 범위 안 글자의 한 줄 높이(px) 최대.
///
/// 글자마다 `글자 크기 × 자기 언어 슬롯 글꼴의 한 줄 높이 배율` 을 잰다. 고정 줄 간격은
/// 고정값이 피치이므로 대상이 아니다. 워드 줄 높이를 쓰지 않는 문서(`word_line_factors`
/// 없음)는 `None` 이다.
fn word_compat_glyph_height(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    line_spacing_type: LineSpacingType,
    range: std::ops::Range<usize>,
) -> Option<f64> {
    let factors = styles.word_line_factors.as_deref()?;
    if matches!(line_spacing_type, LineSpacingType::Fixed) {
        return None;
    }
    let mut largest = 0.0f64;
    for (index, ch) in para
        .text
        .chars()
        .enumerate()
        .skip(range.start)
        .take(range.end.saturating_sub(range.start))
    {
        if ch == '\u{FFFC}' || ch.is_control() && ch != '\t' {
            continue;
        }
        let utf16_pos = para
            .char_offsets
            .get(index)
            .copied()
            .unwrap_or(index as u32);
        let style_id = find_active_char_shape(&para.char_shapes, utf16_pos);
        // 빈칸은 영문 슬롯 글꼴로 잰다(한글 사이 빈칸도 같다).
        let lang = if ch == ' ' {
            1
        } else {
            crate::renderer::style_resolver::detect_lang_category(ch)
        };
        largest = largest.max(word_compat_scaled(styles, factors, style_id, lang));
    }
    Some(largest)
}

fn word_compat_scaled(
    styles: &ResolvedStyleSet,
    factors: &[[f64; 7]],
    style_id: u32,
    lang: usize,
) -> f64 {
    let size = styles
        .char_styles
        .get(style_id as usize)
        .map_or(0.0, |style| style.font_size);
    let factor = factors
        .get(style_id as usize)
        .map_or(1.0, |slots| slots[lang.min(6)]);
    size * factor
}

/// [#8582] 워드 호환 문서의 문단 끝 표지 한 줄 높이(px): 끝 글자 모양의 영문 슬롯 글꼴로 잰다.
fn word_compat_mark_size(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    line_spacing_type: LineSpacingType,
) -> Option<f64> {
    let factors = styles.word_line_factors.as_deref()?;
    if matches!(line_spacing_type, LineSpacingType::Fixed) {
        return None;
    }
    let end_pos = para.char_count.checked_sub(1)?;
    Some(word_compat_scaled(
        styles,
        factors,
        find_active_char_shape(&para.char_shapes, end_pos),
        1,
    ))
}

/// [#8582] 워드 호환 문서에서 저장 줄 없는 빈 문단의 한 줄 높이(px).
/// 빈 문단은 끝 표지(영문 슬롯 글꼴)로 잰다. 한글 문서·고정 줄 간격은 `None` 이다.
pub(crate) fn word_compat_empty_paragraph_font_size(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    line_spacing_type: LineSpacingType,
) -> Option<f64> {
    word_compat_mark_size(para, styles, line_spacing_type)
}

/// [#8582] 호환 대상이 MS 워드인 문서의 한 줄 높이(px). 줄 높이 글자 크기 자리에 쓴다.
///
/// 범위 안 글자의 최대이고, 문단 끝 표지를 포함하면 표지도 넣는다.
pub(crate) fn word_compat_line_font_size(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    line_spacing_type: LineSpacingType,
    range: std::ops::Range<usize>,
    include_paragraph_end: bool,
) -> Option<f64> {
    let glyph = word_compat_glyph_height(para, styles, line_spacing_type, range)?;
    let mark = include_paragraph_end
        .then(|| word_compat_mark_size(para, styles, line_spacing_type))
        .flatten()
        .unwrap_or(0.0);
    Some(glyph.max(mark))
}

/// [#8582] 워드 호환 문서의 문단 마지막 줄 보정량(px, 줄 상자 아래에 더한다).
///
/// 문단 끝 표지(영문 슬롯 글꼴)의 한 줄 높이가 그 줄 글자들보다 크면 줄 피치는
/// `줄 간격(표지 한 줄) + 줄 글자의 아래쪽(한 줄 높이의 1/4)` 이다(데스크톱 한컴 인쇄:
/// 함초롬바탕 한글 + 맑은 고딕 표지 11pt 2371 HU = 1902 + 465). 표지 글꼴이 줄 글자에도
/// 쓰이거나 표지가 더 작으면 0 이다. 빈 문단도 0 이다.
fn word_compat_last_line_extra_px(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    line_spacing_type: LineSpacingType,
    range: std::ops::Range<usize>,
) -> f64 {
    let Some(glyph) = word_compat_glyph_height(para, styles, line_spacing_type, range) else {
        return 0.0;
    };
    let mark = word_compat_mark_size(para, styles, line_spacing_type).unwrap_or(0.0);
    if glyph > 0.0 && mark > glyph + 1e-6 {
        glyph * 0.25
    } else {
        0.0
    }
}

/// [#8582] 워드 호환 문서의 줄 상자를 한컴 워드 호환 규칙으로 고친다(HU).
///
/// 기준선은 한 줄 높이의 3/4 이고 줄 간격은 줄 상자에 담는다. 고정 줄 간격은 고정값이 줄
/// 높이(간격 0)이고 기준선은 그
/// 4/5 다(데스크톱 한컴 인쇄: 함초롬바탕 10pt 첫 줄 기준선 1270 HU, 고정 1800 HU 기준선
/// 1440 HU). 한글 문서는 바꾸지 않는다.
pub(crate) fn word_compat_reframe(
    styles: &ResolvedStyleSet,
    line_spacing_type: LineSpacingType,
    line_spacing_value: f64,
    dpi: f64,
    line_height: i32,
    text_height: i32,
    line_spacing: i32,
) -> Option<WordCompatFrame> {
    styles.word_line_factors.as_ref()?;
    if matches!(line_spacing_type, LineSpacingType::Fixed) {
        let fixed = round_px_to_hwpunit(line_spacing_value, dpi);
        return (fixed > 0).then(|| WordCompatFrame {
            line_height: fixed,
            text_height: fixed,
            baseline_distance: (fixed as f64 * 0.8).round() as i32,
            line_spacing: 0,
        });
    }
    // 줄 간격은 줄 상자에 담는다(워드는 배수 줄 간격을 줄 높이로 본다). 칸 높이처럼 마지막 줄
    // 뒤 간격을 빼는 소비자도 이 간격을 칸 안에 둔다(데스크톱 한컴: 160% 칸 문단의 칸 높이).
    // 글자 높이도 같은 상자로 둔다. 그리기가 저장 글자 높이를 줄 높이로 되돌리지 않게 한다.
    Some(WordCompatFrame {
        line_height: line_height + line_spacing,
        text_height: line_height + line_spacing,
        baseline_distance: (text_height as f64 * 0.75).round() as i32,
        line_spacing: 0,
    })
}

/// 워드 호환 문서의 저장된 칸 줄도 [`word_compat_reframe`] 처럼 줄 간격을 줄 상자에 담는다.
///
/// 한/글 문서의 칸 높이는 마지막 줄 뒤 간격을 부호와 관계없이 뺀다. 워드 호환 문서는 더한다.
/// 한컴 2020 인쇄에서 줄 1561·간격 −312인 칸의 행은 1561 − 312 + 여백 282 = 1531 HU이고, 같은
/// 문서의 호환 대상만 HWP201X로 바꾸면 1843 HU다. 간격 168인 칸도 그만큼 다르다. 기준선과
/// 다음 줄까지의 전진은 바뀌지 않는다.
pub(crate) fn word_compat_stored_cell_lines(lines: &mut [super::ComposedLine]) {
    for line in lines {
        let height = line.line_height + line.line_spacing;
        if height > 0 {
            line.line_height = height;
            line.line_spacing = 0;
        }
    }
}

/// [#8582] 워드 호환 문서에서 글자처럼 취급한 개체가 높이를 정한 줄.
///
/// 개체 아래끝이 기준선이고, 그 아래에 문단 끝 표지의 아래쪽(한 줄 높이의 1/4)이 붙는다
/// (데스크톱 한컴 인쇄: 함초롬바탕 11pt 문단의 글자처럼 취급한 표 아래 465 HU). 고정 줄
/// 간격과 한글 문서는 바꾸지 않는다.
fn word_compat_object_row(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    line_spacing_type: LineSpacingType,
    dpi: f64,
    seg: &mut LineSeg,
    object_height: i32,
) {
    if seg.line_height != object_height || object_height <= 0 {
        return;
    }
    let Some(mark) = word_compat_mark_size(para, styles, line_spacing_type) else {
        return;
    };
    // 개체 줄은 줄 높이가 개체 상자이고 그 뒤 간격이 줄 아래 몫이다(한/글 문서의 개체 줄과
    // 같은 짜임). 아래쪽을 간격에 둬야 개체 높이로 흐름을 세는 소비자도 같은 값을 쓴다.
    seg.baseline_distance = object_height;
    seg.line_spacing = round_px_to_hwpunit(mark * 0.25, dpi);
}

/// [#8582] [`word_compat_reframe`] 의 결과.
pub(crate) struct WordCompatFrame {
    pub(crate) line_height: i32,
    pub(crate) text_height: i32,
    pub(crate) baseline_distance: i32,
    pub(crate) line_spacing: i32,
}

/// 표시되지 않는 문단 끝 문자도 마지막 줄의 글자모양 높이를 소유한다.
/// 문자 수는 확장 제어를 포함한 원본 UTF-16 축이므로 표시 문자열 길이로 대신하지 않는다.
pub(crate) fn paragraph_end_font_size_px(para: &Paragraph, styles: &ResolvedStyleSet) -> f64 {
    let Some(end_pos) = para.char_count.checked_sub(1) else {
        return 0.0;
    };
    let id = find_active_char_shape(&para.char_shapes, end_pos);
    styles
        .char_styles
        .get(id as usize)
        .map(|style| style.font_size)
        .unwrap_or(0.0)
}

/// 비-글자취급 개체(표·그림·도형)의 기준 문자 위치(텍스트 문자 인덱스)와 그 문자의 글꼴 크기(px).
///
/// 개체가 글자처럼 흐르지 않아도 기준 문자는 문단 텍스트의 한 글자이고, 한컴은 그 글자의
/// 글자모양을 줄 높이에 넣는다. 한컴 저장본에서 첫 줄의 개체 기준 문자 글자모양이 그 줄의
/// 다른 글자보다 클 때 저장 줄 높이는 언제나 기준 문자 쪽 크기다(`samples/`·10k 코퍼스 HWP
/// 표본 스캔 11/11, 반례 0 — 예: 1600/1200 → 1600, 2000/1400 → 2000). 기준 문자가 더 작으면
/// 텍스트 크기가 남는다(71건). 글자처럼 취급하는 개체는 개체 높이로 줄을 만드는 별도 경로가
/// 소유한다.
fn floating_anchor_char_font_sizes(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
) -> Vec<(usize, f64)> {
    match floating_anchor_char_font_sizes_with_storage(para, styles, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn floating_anchor_char_font_sizes_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    storage: &S,
) -> Result<Vec<(usize, f64)>, S::Error> {
    Ok({
        if para.controls.is_empty() || para.char_shapes.is_empty() {
            return Ok(Vec::new());
        }
        let text_positions = para.try_control_text_positions(storage)?;
        let utf16_positions = para.control_utf16_positions_with_storage(storage)?;
        storage.collect(
            para.controls
                .iter()
                .zip(text_positions)
                .zip(utf16_positions)
                .filter(|((ctrl, _), _)| match ctrl {
                    Control::Table(table) => !table.common.treat_as_char,
                    Control::Picture(pic) => !pic.common.treat_as_char,
                    Control::Shape(shape) => !shape.common().treat_as_char,
                    _ => false,
                })
                .filter_map(|((_, text_pos), utf16_pos)| {
                    let id = find_active_char_shape(&para.char_shapes, utf16_pos);
                    styles
                        .char_styles
                        .get(id as usize)
                        .map(|style| style.font_size)
                        .filter(|fs| *fs > 0.0)
                        .map(|fs| (text_pos, fs))
                }),
        )?
    })
}

/// `range` 줄에 놓인 개체 기준 문자의 가장 큰 글꼴 크기(px). 문단 끝 기준 문자는 마지막 줄 소속이다.
fn floating_anchor_font_size_px(
    anchors: &[(usize, f64)],
    range: Range<usize>,
    is_last_line: bool,
    text_len: usize,
) -> f64 {
    anchors
        .iter()
        .filter(|(pos, _)| range.contains(pos) || (is_last_line && *pos == text_len))
        .map(|(_, fs)| *fs)
        .fold(0.0, f64::max)
}

/// 머리말·꼬리말의 내용은 별도 영역에 그리지만 원본의 제어문자는 자신을
/// 포함하는 본문 줄의 글자 높이에 참여한다.
fn header_footer_anchor_font_sizes<S: Storage>(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    storage: &S,
) -> Result<Vec<(usize, f64)>, S::Error> {
    let is_header_footer =
        |control: &Control| matches!(control, Control::Header(_) | Control::Footer(_));
    if !para.controls.iter().any(is_header_footer) {
        return Ok(Vec::new());
    }
    let positions = para.try_control_text_positions(storage)?;
    let offsets = para.control_utf16_positions_with_storage(storage)?;
    storage.collect(
        para.controls
            .iter()
            .zip(positions)
            .zip(offsets)
            .filter(|((control, _), _)| is_header_footer(control))
            .filter_map(|((_, position), offset)| {
                let id = find_active_char_shape(&para.char_shapes, offset);
                styles
                    .char_styles
                    .get(id as usize)
                    .map(|style| (position, style.font_size))
            }),
    )
}

/// 재조판에 쓰는 실제 흐름 크기에 일반 여백과 그림자가 차지하는 몫을 포함한다.
///
/// 위·아래 캡션과 그 간격도 줄 높이에 든다. 한컴이 저장한 줄이 그렇다
/// (`samples/3-10월_교육_통합_2022.hwp`: 도형 8070 + 간격 141 + 캡션 700 = 줄 8911,
/// `samples/hwpx/aift.hwpx`: 26907 + 850 + 1200 = 28957). 그리는 쪽(`tac_object_box_height_px`)과
/// 글자처럼 취급 그림(`inline_picture_occupied_size_hu`)도 같은 상자를 쓴다.
pub(super) fn tac_shape_box_hu(shape: &crate::model::shape::ShapeObject) -> (i32, i32) {
    use crate::model::shape::CaptionDirection;
    let [left, right, top, bottom] = super::inline_shape_outsets_hu(shape);
    let caption = super::shape_caption_for_layout(shape).filter(|caption| {
        !caption.paragraphs.is_empty()
            && matches!(
                caption.direction,
                CaptionDirection::Top | CaptionDirection::Bottom
            )
    });
    let caption_height = caption.as_ref().map_or(0, |cap| {
        let dpi = crate::renderer::DEFAULT_DPI;
        i32::from(cap.spacing).saturating_add(crate::renderer::px_to_hwpunit(
            super::caption_height_px(&caption, dpi),
            dpi,
        ))
    });
    (
        shape.flow_width_hu().saturating_add(left + right),
        shape
            .flow_height_hu()
            .saturating_add(top + bottom)
            .saturating_add(caption_height),
    )
}

fn inline_control_line_height_hwp(para: &Paragraph) -> Option<i32> {
    inline_control_line_metrics_hwp(para).map(|(height, _)| height)
}

/// 문단의 글자처럼 취급 개체 가운데 가장 큰 높이와, 기준선 위로 가장 많이 올라가는 거리.
fn inline_control_line_metrics_hwp(para: &Paragraph) -> Option<(i32, i32)> {
    para.controls
        .iter()
        .filter_map(|ctrl| {
            let height = inline_control_line_box_height_hwp(ctrl)?;
            let ascent = flow_inline_baseline_hwp(ctrl, height)
                .unwrap_or_else(|| baseline_distance_hwp(height));
            Some((height, ascent))
        })
        .reduce(|(height, ascent), (other_height, other_ascent)| {
            (height.max(other_height), ascent.max(other_ascent))
        })
}

fn inline_control_line_box_height_hwp(control: &Control) -> Option<i32> {
    let height = match control {
        Control::Picture(pic) if pic.common.treat_as_char => {
            Some(super::inline_picture_occupied_size_hu(pic).1)
        }
        Control::Shape(shape) if shape.common().treat_as_char => Some(tac_shape_box_hu(shape).1),
        Control::Table(table) if table.common.treat_as_char => Some(table.common.height as i32),
        Control::Equation(eq) if eq.common.treat_as_char => {
            Some(crate::renderer::equation::flow_height_hwp(eq) as i32)
        }
        Control::Form(form) if form.common.treat_as_char => Some(form.height as i32),
        _ => None,
    };
    height.filter(|height| *height > 0)
}

pub(crate) fn inline_control_size_hwp(ctrl: &Control) -> Option<(i32, i32)> {
    match inline_control_size_hwp_with_storage(ctrl, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn inline_control_size_hwp_with_storage<S: crate::storage::Storage>(
    ctrl: &Control,
    storage: &S,
) -> Result<Option<(i32, i32)>, S::Error> {
    Ok({
        let (width, height) = match ctrl {
            Control::Picture(pic) if pic.common.treat_as_char => {
                super::inline_picture_metrics::inline_picture_occupied_size_hu_with_storage(
                    pic, storage,
                )?
            }
            Control::Shape(shape) if shape.common().treat_as_char => tac_shape_box_hu(shape),
            Control::Table(table) if table.common.treat_as_char => {
                // [#5785 후속] 선언 폭 우선 — 원시 열 합은 행별 구획이 다른 표에서 과대집계된다.
                let width = table.flow_width_hu_with_storage(storage)? as i32;
                (width, table.common.height as i32)
            }
            Control::Equation(eq) if eq.common.treat_as_char => (
                crate::renderer::equation::inline_box::horizontal_metrics(eq).occupied_width_hwp(),
                crate::renderer::equation::flow_height_hwp(eq) as i32,
            ),
            Control::Form(form) if form.common.treat_as_char => {
                (form.width as i32, form.height as i32)
            }
            _ => return Ok(None),
        };

        if width > 0 && height > 0 {
            Some((width, height))
        } else {
            None
        }
    })
}

/// 줄의 점유 상자는 표 본체와 바깥 여백을 함께 포함한다.
/// 별도 줄의 너비 판정과 같은 줄의 높이 발행이 동일한 메트릭을 소비한다.
pub(crate) fn inline_control_occupied_size_hwp(
    control: &Control,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<(i32, i32)> {
    match inline_control_occupied_size_hwp_with_storage(
        control,
        styles,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn inline_control_occupied_size_hwp_with_storage<S: crate::storage::Storage>(
    control: &Control,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<Option<(i32, i32)>, S::Error> {
    Ok({
        if let Control::Table(table) = control {
            if let Some(measured) =
                super::measured_reflow_inline_table_with_storage(table, styles, dpi, storage)?
            {
                let Some(width) = i32::try_from(table.flow_width_hu_with_storage(storage)?)
                    .ok()
                    .map(|width| {
                        width
                            .saturating_add(i32::from(table.outer_margin_left))
                            .saturating_add(i32::from(table.outer_margin_right))
                    })
                else {
                    return Ok(None);
                };
                let height = px_to_hwpunit(measured.total_height, dpi)
                    .saturating_add(i32::from(table.outer_margin_top))
                    .saturating_add(i32::from(table.outer_margin_bottom));
                return Ok((width > 0 && height > 0).then_some((width, height)));
            }
        }

        let Some((mut width, mut height)) = inline_control_size_hwp_with_storage(control, storage)?
        else {
            return Ok(None);
        };
        if let Control::Table(table) = control {
            // 줄은 실제로 그리는 표를 담는다. 편집으로 셀 내용이 선언 높이를 넘으면 행이
            // 자라고, 행 합이 선언보다 작으면 한/글은 그 행 높이로 그리고 다음 줄을 잇는다
            // (선언 8160HU·행 합 7536HU 결재문서 표, 한/글 2020 Print). 선언값으로 줄을
            // 발행하면 뒤 내용이 그 차이만큼 내려간다.
            let measured = crate::renderer::height_measurer::HeightMeasurer::new(dpi)
                .with_session_edited(true)
                .measure_table_with_storage(table, 0, 0, styles, storage)?;
            // 위/아래 캡션도 인라인 개체가 소유하는 물리 상자다. 표 본체만
            // 발행하면 캡션 글줄에 다음 개체가 놓이고 저장 줄도 그 높이로 굳는다.
            let measured_hu = (measured.total_height * 7200.0 / dpi).round() as i32;
            if measured_hu > 0 {
                height = measured_hu;
            }
            width = width
                .saturating_add(i32::from(table.outer_margin_left))
                .saturating_add(i32::from(table.outer_margin_right));
            height = height
                .saturating_add(i32::from(table.outer_margin_top))
                .saturating_add(i32::from(table.outer_margin_bottom));
        }
        Some((width, height))
    })
}

fn inline_control_spacing_height_hwp(control: &Control) -> Option<i32> {
    match control {
        Control::Equation(equation)
            if equation.common.treat_as_char && equation.common.affect_line_spacing =>
        {
            Some(crate::renderer::equation::flow_height_hwp(equation) as i32)
        }
        _ => None,
    }
}

/// [#7160] 프레임 채움 전용 — **글자처럼 취급 표**도 인라인 토큰으로 싣는다.
///
/// 일반 경로는 표를 `control 배치 경로`에 두려고 제외하지만(#3211), 저장 줄이 없는 host 는
/// 이 채움이 줄 경계의 유일한 소유자다. 표 폭을 안 실으면 줄에 남은 폭보다 넓은 표가
/// 줄바꿈 없이 앞 글자 뒤에 붙는다(`distribution_doc.hwpx` 3쪽 — 표가 본문 오른쪽 밖으로 나간다).
fn flow_inline_controls_with_tac_tables(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Vec<FlowInlineControl> {
    match flow_inline_controls_with_tac_tables_with_storage(
        para,
        styles,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

fn flow_inline_controls_with_tac_tables_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<Vec<FlowInlineControl>, S::Error> {
    Ok({
        let text_len = para.text.chars().count();
        let mut controls = flow_inline_controls_with_storage(para, styles, storage)?;
        for ((control, char_position), utf16_position) in para
            .controls
            .iter()
            .zip(para.try_control_text_positions(storage)?)
            .zip(para.control_utf16_positions_with_storage(storage)?)
        {
            let Control::Table(table) = control else {
                continue;
            };
            if !table.common.treat_as_char || char_position >= text_len {
                continue;
            }
            let Some((width_hwp, height_hwp)) =
                inline_control_occupied_size_hwp_with_storage(control, styles, dpi, storage)?
            else {
                continue;
            };
            storage.push(
                &mut controls,
                FlowInlineControl {
                    char_position,
                    utf16_position,
                    width_hwp,
                    height_hwp,
                    baseline_distance_hwp: None,
                    spacing_height_hwp: inline_control_spacing_height_hwp(control),
                },
            )?;
        }
        storage.bytes(std::mem::size_of_val(controls.as_slice()))?;
        controls.sort_by_key(|control| control.char_position);
        controls
    })
}

#[path = "inline_control_flow.rs"]
mod inline_control_flow;
use inline_control_flow::{flow_inline_controls, flow_inline_controls_with_storage};

fn flow_inline_baseline_hwp(control: &Control, _height_hwp: i32) -> Option<i32> {
    match control {
        // 현재 브랜치의 공통 수식 메트릭을 일반 흐름과 편집 프레임이 함께 소비한다.
        Control::Equation(equation) => {
            let baseline = crate::renderer::equation::flow_metrics_hwp(equation).2;
            (baseline > 0).then_some(baseline)
        }
        _ => None,
    }
}

/// Controls that claim no inline advance and own no layout box of their own.
///
/// Structural section/column markers qualify because the caller's current
/// Frame already embodies their resolved page/column geometry. A field
/// (`ClickHere` and friends) qualifies for a different reason that reaches the
/// same place: it is a *marker pair* around ordinary paragraph text.
/// `inline_control_size_hwp` returns `None` for it, so `flow_inline_controls`
/// never emits a token for it and the fill measures it as nothing.
///
/// Fields have to be in this set, because the alternative is that a body
/// paragraph carrying one has **no layout owner at all**. That is the state
/// `hwp_doc_fill_fields` leaves behind: `set_field_text_at`
/// (`queries/field_query.rs`) replaces the field's text and shifts the stored
/// `LineSeg` offsets, but never calls `reflow_line_segs`, so a paragraph that
/// went from 9 bytes to 5,109 still carries the one record that described the
/// empty form. Nothing downstream re-wraps it if the frame declines to look.
/// **A property, not a list.** This used to enumerate three variants, and the
/// enumeration was the defect: `Bookmark`, `PageNumberPos`, `PageHide`,
/// `HiddenComment` and HWP3's `Hyperlink` are every bit as width-neutral as a
/// `Field`, and a body paragraph carrying one had no layout owner at all — it
/// fell to `compose_lines`' 45-character heuristic with no stored record, or
/// got no repair with a stale one. HWP5/HWPX hyperlinks escaped only by an
/// accident of parsing: `%hlk` becomes a `Control::Field` through a prefix
/// test. Fields were added to the list for exactly this reason once already;
/// the class was the thing to fix.
///
/// The property is: **contributes no inline width, and owns no layout box.**
///
/// - No inline width is `inline_control_size_hwp` returning `None` — the same
///   oracle `flow_inline_controls` uses, so a control the fill would measure as
///   nothing is a control the frame may ignore. That is one source of truth
///   rather than two lists that must be kept in step.
/// - No layout box of its own is the closed set below. It cannot come from the
///   width oracle, because a *floating* Picture, Shape or Table also returns
///   `None` there — they contribute no inline width precisely because they are
///   laid out elsewhere. A body frame carries no exclusion for them
///   (`models_exclusions()` is false), so it must decline and leave them with
///   their established owner; that is what `layout_picture_band` exists for.
///
/// Enumerating the controls that *have* geometry rather than the ones that do
/// not also fails in the safer direction. A control variant nobody has
/// classified is laid out as ordinary text by the frame, which is at worst the
/// same treatment its text would get anyway — where the previous shape left the
/// whole paragraph unowned.
pub(crate) fn control_is_width_neutral_marker(control: &Control) -> bool {
    inline_control_size_hwp(control).is_none() && !control_owns_a_layout_box(control)
}

/// 폭은 없지만 줄의 내용인 확장 제어 문자 — 필드 시작·책갈피·새 번호·감추기·쪽 번호
/// 위치·쪽 번호 제어·찾아보기 표식 등.
///
/// [#8684] 그 뒤 남은 폭에 들지 않는 글자처럼 취급 개체가 오면 한/글은 이 제어 문자만 담은
/// 첫 줄(글자 높이)을 두고 개체를 다음 줄에서 시작한다. 한/글 2020 재저장(누름틀·하이퍼링크·
/// 책갈피·새 번호·감추기·쪽 번호 위치·쪽 번호 제어·찾아보기 표식 8종)이 모두 첫 줄 textpos 0,
/// 개체 줄 textpos 8 로 같다. 구역·단 정의는 줄 내용이 아니라 개체가 첫 줄에 남는다(같은
/// 실험의 단 정의 변형: 줄 하나). 숨은 설명은 확인하지 못해(합성본의 숨은 설명을 한/글이
/// 재저장 때 버렸다) 종전대로 둔다. 자기 상자를 갖는 개체·각주·머리말은 여기에 들지 않는다.
pub(crate) fn control_is_line_content_marker(control: &Control) -> bool {
    !matches!(
        control,
        Control::SectionDef(_) | Control::ColumnDef(_) | Control::HiddenComment(_)
    ) && control.occupies_ctrl_char_slot()
        && control_is_width_neutral_marker(control)
}

/// 본문 글과 각주 참조만 줄 폭을 소비하는 문단. 각주 내용은 별도 영역에 조판한다.
pub(crate) fn is_footnote_text_host(para: &Paragraph) -> bool {
    let mut has_note = false;
    for control in &para.controls {
        match control {
            Control::Footnote(_) => has_note = true,
            marker if control_is_width_neutral_marker(marker) => {}
            _ => return false,
        }
    }
    has_note
}

/// Controls that resolve their own geometry, inline or floating, and therefore
/// have a layout owner that is not this frame.
///
/// `Header`/`Footer`/`Footnote`/`Endnote` are nested flows with their own
/// frames; the rest carry a `CommonObjAttr` box. `Footnote`/`Endnote` also
/// occupy a flow slot (`Control::is_logical_inline`).
fn control_owns_a_layout_box(control: &Control) -> bool {
    matches!(
        control,
        Control::Table(_)
            | Control::Shape(_)
            | Control::Picture(_)
            | Control::Equation(_)
            | Control::Form(_)
            | Control::Header(_)
            | Control::Footer(_)
            | Control::Footnote(_)
            | Control::Endnote(_)
    )
}

/// [#6102] 자리차지(TopAndBottom) 비-TAC 표는 자기 레이아웃 상자를 갖지만
/// **줄 폭**은 소비하지 않는다 — 세로 밴드를 예약할 뿐 본문 프레임의 가로
/// 줄바꿈에는 폭-중립이다. 결재문서본문 계열(구역 첫 문단 + 자리차지 표
/// host)의 저장 `textpos` 가 실폭보다 길게 적혀 있을 때, 프레임이 표 컨트롤
/// 때문에 사양하면 검증(admission)조차 못 해 본문 첫 줄이 우단 밖까지
/// 그려진다(36360328 +75px — 한글 2020 은 재래핑한다). 어울림(Square)은
/// 배제 밴드가 줄 폭을 바꾸므로, 그림/도형 float 는 별도 계보
/// (`layout_picture_band`)가 소유하므로 계속 사양한다.
fn control_is_line_width_neutral_float_table(control: &Control) -> bool {
    matches!(control, Control::Table(t)
        if !t.common.treat_as_char
            && matches!(t.common.text_wrap, crate::model::shape::TextWrap::TopAndBottom))
}

/// 자리차지(TopAndBottom)·글 뒤·글 앞 비-TAC 그림·도형은 자기 상자를 부동 개체 소유자가
/// 배치하고, 같은 문단 본문 줄의 **폭**은 바꾸지 않는다 — 표의 같은 계약
/// (`control_is_line_width_neutral_float_table`)과 같은 축이다. 어울림(Square)·
/// Tight·Through 는 배제 밴드가 줄 폭을 바꾸므로 들지 않는다(`layout_picture_band` 소유).
/// 캡션은 개체 상자의 일부라 줄과 무관하다.
pub(crate) fn control_is_line_width_neutral_float_object(control: &Control) -> bool {
    use crate::model::shape::TextWrap;
    let common = match control {
        Control::Picture(picture) => &picture.common,
        Control::Shape(shape) => shape.common(),
        _ => return false,
    };
    !common.treat_as_char
        && matches!(
            common.text_wrap,
            TextWrap::TopAndBottom | TextWrap::BehindText | TextWrap::InFrontOfText
        )
}

/// 글자처럼 취급하지 않은 어울림(Square) 그림·도형 — 그림 밴드 프레임이 받는 부동 개체.
pub(crate) fn control_is_square_float_object(control: &Control) -> bool {
    let common = match control {
        Control::Picture(picture) => &picture.common,
        Control::Shape(shape) => shape.common(),
        _ => return false,
    };
    !common.treat_as_char && matches!(common.text_wrap, crate::model::shape::TextWrap::Square)
}

/// [#8399] 본문 줄에 배제 밴드를 거는 개체 — 비-TAC 그림(어울림이 아니면 밴드 계산이 사양한다)과
/// 어울림·Tight·Through 비-TAC 도형. [`layout_picture_band`] 가 이 밴드의 유일한 소유자다.
pub(crate) fn control_owns_body_band(control: &Control) -> bool {
    match control {
        Control::Picture(picture) => !picture.common.treat_as_char,
        Control::Shape(shape) => {
            crate::renderer::float_placement::shape_wraps_beside_text(shape.common())
        }
        _ => false,
    }
}

/// 본문 줄의 자리를 바꾸는 개체인가. [`control_owns_body_band`]의 개체에, 줄 폭은 그대로 두고
/// 겹치는 줄을 아래로 내리는 자리차지 도형·수식을 더한다.
pub(crate) fn control_moves_body_rows(control: &Control) -> bool {
    control_owns_body_band(control) || control_owns_topbottom_band(control)
}

/// 단 전체 폭을 비우는 자리차지 그림·도형·수식인가. 이 개체만 있는 문단은 줄 폭이 깎이지 않고
/// 개체와 겹치는 줄이 개체 아래로 내려간다.
pub(crate) fn control_owns_topbottom_band(control: &Control) -> bool {
    let common = match control {
        Control::Picture(picture) => &picture.common,
        Control::Shape(shape) => shape.common(),
        Control::Equation(equation) => &equation.common,
        _ => return false,
    };
    crate::renderer::float_placement::is_para_topbottom_float(common)
}

/// [#8399] 줄 조각 `(column_start, segment_width)` 가 문단 상자보다 깎였는가(HWPUNIT).
///
/// 밴드 소유자가 낸 줄([`Paragraph::layout_float_band`])도 개체와 겹치지 않는 줄은 문단 상자
/// 그대로다 — 그 줄은 평범한 줄 배치를 따르고, 깎인 줄만 저장 줄 상자로 그린다. 허용 오차는
/// 격자 스냅(4HU)보다 넉넉하고 글자 한 칸보다 작다.
pub(crate) fn row_is_carved_from_box(
    column_start: i32,
    segment_width: i32,
    paragraph_box: &Range<i32>,
) -> bool {
    const BOX_TOLERANCE_HU: u32 = 200;
    segment_width > 0
        && (column_start.abs_diff(paragraph_box.start) > BOX_TOLERANCE_HU
            || column_start
                .saturating_add(segment_width)
                .abs_diff(paragraph_box.end)
                > BOX_TOLERANCE_HU)
}

/// 어울림(Square)·Tight·Through 비-TAC 도형. 이 배제 밴드는 [`layout_picture_band`] 가 편집과
/// XML 로드에서 줄로 발행한다(#8399). 줄이 하나도 없는 host(밴드가 본문 줄과 겹치지 않아 발행할 것이
/// 없던 경우)는 렌더 프레임이 전폭으로 채운다 — 이 도형 때문에 사양하면 같은 문단의 글자처럼 개체가
/// 줄 높이를 잃어 편집 직후·HWP 저장본과 HWPX 저장본의 배치가 갈린다(#8282).
pub(crate) fn control_is_float_shape_beside_text(control: &Control) -> bool {
    matches!(control, Control::Shape(shape)
        if crate::renderer::float_placement::shape_wraps_beside_text(shape.common()))
}

/// 글자 전진폭을 다시 측정한 수식의 첫 소유 줄만 저장 캐시 경계로 삼는다.
/// 상자 높이가 이미 현재 값이어도 같은 재측정 증거를 소비하며 저장 폭은 보존한다.
/// 앞쪽의 정상 줄과 각주 앵커까지 함께 재조판하면 무관한 문단 배치가 바뀐다.
pub(super) fn remeasured_equation_start_row(para: &Paragraph) -> Option<usize> {
    let positions = super::find_render_inline_control_positions(para);
    para.controls
        .iter()
        .enumerate()
        .filter_map(|(index, control)| {
            let Control::Equation(equation) = control else {
                return None;
            };
            if !equation.common.treat_as_char
                || (crate::renderer::equation::flow_width_hwp(equation) == equation.common.width
                    && !crate::renderer::equation::current_simple_math_advance_was_remeasured(
                        equation,
                    ))
            {
                return None;
            }
            let position = *positions.get(index)?;
            let chars = para.text.chars().count();
            para.line_segs
                .iter()
                .enumerate()
                .rev()
                .find_map(|(row, _)| {
                    let (start, _) = super::utf16_range_to_text_range(
                        &para.char_offsets,
                        para.line_seg_text_start(row),
                        u32::MAX,
                        chars,
                    );
                    (start <= position).then_some(row)
                })
        })
        .min()
}

/// 글앞/글뒤 비-TAC 표는 종이층에 놓여 줄 폭도 세로 밴드도 소비하지 않는다.
/// 저장 줄 없는 문단에서 이 표만 가진 host 의 줄바꿈은 글자 폭이 정한다.
/// 같은 종이층의 글앞/글뒤 그림·도형도 줄 폭에 중립이라 함께 둘 수 있다.
pub(super) fn supports_overlay_table_frame_controls(para: &Paragraph) -> bool {
    let is_overlay = |common: &crate::model::shape::CommonObjAttr| {
        !common.treat_as_char
            && matches!(
                common.text_wrap,
                crate::model::shape::TextWrap::InFrontOfText
                    | crate::model::shape::TextWrap::BehindText
            )
    };
    let mut overlay_tables = 0usize;
    for control in &para.controls {
        match control {
            Control::Table(table) if is_overlay(&table.common) => {
                overlay_tables += 1;
            }
            Control::Picture(pic) if is_overlay(&pic.common) => {}
            Control::Shape(shape) if is_overlay(shape.common()) => {}
            other if control_is_width_neutral_marker(other) => {}
            _ => return false,
        }
    }
    overlay_tables > 0
}

/// 표 없이 글앞/글뒤 그림·도형만 가진 저장 줄 없는 host.
///
/// 같은 종이층 개체라 줄 폭에 중립이다. 개체 없는 저장 줄 없는 문단과 같이 글자만
/// 실제 폭 프레임으로 조판한다.
pub(super) fn supports_overlay_shape_frame_controls(para: &Paragraph) -> bool {
    let is_overlay = |common: &crate::model::shape::CommonObjAttr| {
        !common.treat_as_char
            && matches!(
                common.text_wrap,
                crate::model::shape::TextWrap::InFrontOfText
                    | crate::model::shape::TextWrap::BehindText
            )
    };
    if !para.line_segs.is_empty() {
        return false;
    }
    let mut overlay_objects = 0usize;
    for control in &para.controls {
        match control {
            Control::Picture(pic) if is_overlay(&pic.common) => overlay_objects += 1,
            Control::Shape(shape) if is_overlay(shape.common()) => overlay_objects += 1,
            other if control_is_width_neutral_marker(other) => {}
            _ => return false,
        }
    }
    overlay_objects > 0
}

pub(super) fn supports_cached_body_frame_controls(para: &Paragraph) -> bool {
    let remeasured = remeasured_equation_start_row(para).is_some();
    para.controls.iter().all(|control| {
        control_is_width_neutral_marker(control)
            || control_is_line_width_neutral_float_table(control)
            // Without stored rows, certified non-flow cell paint must not veto
            // the text frame. With stored rows its existing layout owner keeps
            // that geometry; this is not permission to rebuild a saved ladder.
            || (crate::renderer::para_has_no_stored_line_segs(para)
                && crate::model::border_paint::is_cell_frame_paint(control))
            || (remeasured && matches!(control, Control::Equation(eq) if eq.common.treat_as_char))
            // 각주 본문은 단 아래에 따로 놓이고 참조 번호만 본문 폭을 소비한다.
            || matches!(control, Control::Footnote(_))
    })
}

/// The picture-band frame intentionally admits only its floating host, the
/// already-supported treat-as-character Equation flow, and width-neutral
/// markers. Other controls have their own layout owners and must leave this
/// transaction untouched.
/// [#7160] NO_LS 문단의 **글자처럼 취급 표** host 도 프레임이 받는다.
///
/// 배포용(ViewText) 문서는 저장 `LINE_SEG` 가 없어 45자 합성 줄바꿈이 유일한 소유자가 된다.
/// 표를 사양하면 그 합성 줄이 그대로 남아 `(단위 : 천원)` 한 줄이 세 줄로 쪼개지고, 표가
/// 자기 줄을 못 얻어 앞 글자 뒤에 붙는다(`distribution_doc.hwpx` 3쪽). TAC 표는 fill 이
/// 인라인 토큰으로 폭을 계상하므로 그림과 같은 축이다.
pub(super) fn supports_tac_table_band_frame_controls(para: &Paragraph) -> bool {
    tac_table_band_count(para).is_some_and(|tables| {
        tables == 1 || (tables > 1 && crate::renderer::para_has_no_stored_line_segs(para))
    })
}

/// 글자처럼 취급한 표를 줄 구성이 함께 놓을 수 있는 문단이면 그 표의 수. 다른 배치가 소유하는
/// 컨트롤이 있으면 `None`.
fn tac_table_band_count(para: &Paragraph) -> Option<usize> {
    let mut tac_tables = 0usize;
    for control in &para.controls {
        match control {
            Control::Table(table) if table.common.treat_as_char => tac_tables += 1,
            Control::Picture(picture) if picture.common.treat_as_char => {}
            Control::Equation(equation) if equation.common.treat_as_char => {}
            // 머리말/꼬리말은 본문 바깥의 별도 프레임이다. 본문 줄의 너비·높이를
            // 소비하지 않으므로 NO_LS 인라인 표의 줄 구성에서 사양할 이유가 없다.
            Control::Header(_) | Control::Footer(_) => {}
            // 각주·미주 내용은 따로 놓이고 참조 번호만 줄 폭을 쓴다. 사양하면 같은 줄의 표가
            // 줄 높이에서 빠져 뒤 문단이 표와 겹친다.
            Control::Footnote(_) | Control::Endnote(_) => {}
            other if control_is_width_neutral_marker(other) => {}
            _ => return None,
        }
    }
    Some(tac_tables)
}

/// [#10968] 글자처럼 취급한 표와 글줄 폭을 차지하지 않는 떠 있는 개체가 함께 있는 문단.
///
/// 떠 있는 개체는 줄을 나누는 데 관여하지 않으므로, 편집한 줄은 표만 있을 때와 같은 채움으로
/// 나눈다. 「어울림」 개체는 줄 폭을 바꾸므로 들지 않는다.
fn has_inline_table_beside_width_neutral_floats(para: &Paragraph) -> bool {
    use crate::model::shape::TextWrap;
    let mut inline_tables = 0usize;
    let mut floats = 0usize;
    for control in &para.controls {
        match control {
            Control::Table(table) if table.common.treat_as_char => inline_tables += 1,
            Control::Table(table)
                if matches!(
                    table.common.text_wrap,
                    TextWrap::TopAndBottom | TextWrap::BehindText | TextWrap::InFrontOfText
                ) =>
            {
                floats += 1;
            }
            other if control_is_line_width_neutral_float_object(other) => floats += 1,
            Control::Picture(picture) if picture.common.treat_as_char => {}
            Control::Equation(equation) if equation.common.treat_as_char => {}
            Control::Header(_) | Control::Footer(_) => {}
            other if control_is_width_neutral_marker(other) => {}
            _ => return false,
        }
    }
    inline_tables > 0 && floats > 0
}

/// [#10183] 첫 TAC 표 앞이 공백뿐이고 그 앞에 다른 글자처럼 취급 개체가 없는지.
fn leading_tac_table_follows_only_blank_text(para: &Paragraph, text_chars: &[char]) -> bool {
    let positions = para.control_text_positions();
    let Some(first_tac) = para
        .controls
        .iter()
        .zip(positions.iter().copied())
        .filter(
            |(control, _)| matches!(control, Control::Table(table) if table.common.treat_as_char),
        )
        .map(|(_, position)| position)
        .min()
    else {
        return false;
    };
    let other_inline_before =
        para.controls
            .iter()
            .zip(positions.iter().copied())
            .any(|(control, position)| {
                position < first_tac
                    && match control {
                        Control::Picture(picture) => picture.common.treat_as_char,
                        Control::Equation(equation) => equation.common.treat_as_char,
                        _ => false,
                    }
            });
    !other_inline_before
        && text_chars
            .iter()
            .take(first_tac)
            .all(|ch| ch.is_whitespace())
}

/// [#10183] TAC 표 줄 채움의 개체 조건에 폭 없는 자리차지(비 TAC) 표 앵커를 더한다.
/// 자리차지 표는 별도 배치가 자리를 예약하고 글줄 폭을 차지하지 않는다.
fn supports_tac_table_band_frame_controls_with_floating_tables(para: &Paragraph) -> bool {
    let mut tac_tables = 0usize;
    for control in &para.controls {
        match control {
            Control::Table(table) if table.common.treat_as_char => tac_tables += 1,
            Control::Table(_) => {}
            Control::Picture(picture) if picture.common.treat_as_char => {}
            Control::Equation(equation) if equation.common.treat_as_char => {}
            Control::Header(_) | Control::Footer(_) => {}
            other if control_is_width_neutral_marker(other) => {}
            _ => return false,
        }
    }
    tac_tables >= 1
}

pub(crate) fn supports_picture_band_frame_controls(para: &Paragraph) -> bool {
    let mut non_tac_pictures = 0usize;
    let mut has_floating_square_equation = false;
    for control in &para.controls {
        match control {
            Control::Picture(picture) if !picture.common.treat_as_char => {
                non_tac_pictures += 1;
            }
            // 어울림 도형도 어울림 그림과 같은 부동 개체 하나다 — 자기 상자는 도형 소유자가
            // 배치하고, 이 프레임은 같은 문단의 글자·글자처럼 개체 줄을 짠다. 사양하면 저장 줄
            // 없는 문단이 합성 줄로 남아 글자처럼 그림의 줄 높이를 잃는다(#8282).
            square if control_is_square_float_object(square) => {
                non_tac_pictures += 1;
            }
            // 글자처럼 취급 그림은 fill 이 인라인 토큰으로 폭을 계상한다
            // (`inline_control_size_hwp`) — 사양하면 NO_LS 문단에서 인라인
            // 아이콘 폭이 통째로 빠져 후속 텍스트가 아이콘 위에 겹친다.
            Control::Picture(picture) if picture.common.treat_as_char => {}
            Control::Equation(equation) if equation.common.treat_as_char => {}
            Control::Equation(equation)
                if equation.common.text_wrap == crate::model::shape::TextWrap::Square =>
            {
                has_floating_square_equation = true;
            }
            other if control_is_width_neutral_marker(other) => {}
            _ => return false,
        }
    }
    non_tac_pictures <= 1
        && (!has_floating_square_equation
            || (crate::renderer::para_has_no_stored_line_segs(para)
                && para.controls.iter().any(control_is_square_float_object)))
}

/// 자리차지 그림·도형·수식을 든 저장 줄 없는 host. 이 개체들은 개수와 관계없이 줄 폭에
/// 중립이므로 글자와 글자처럼 취급한 개체만 실제 폭으로 채운다.
fn supports_topbottom_object_frame_controls(para: &Paragraph) -> bool {
    para.line_segs.is_empty()
        && para.controls.iter().any(control_owns_topbottom_band)
        && para.controls.iter().all(|control| match control {
            Control::Picture(picture) if picture.common.treat_as_char => true,
            Control::Equation(equation) if equation.common.treat_as_char => true,
            other => control_owns_topbottom_band(other) || control_is_width_neutral_marker(other),
        })
}

/// 각주·미주 본문은 별도 영역에 놓고 번호와 인라인 수식은 본문 줄에서 함께 잰다.
/// 표, 부동 개체 등 별도 배치 주체가 있으면 기존 경로를 따른다.
pub(crate) fn supports_inline_note_host(para: &Paragraph) -> bool {
    let mut note = false;
    for control in &para.controls {
        match control {
            Control::Footnote(_) | Control::Endnote(_) => note = true,
            Control::Equation(eq) if eq.common.treat_as_char => {}
            marker if control_is_width_neutral_marker(marker) => {}
            _ => return false,
        }
    }
    note
}

/// 저장 줄이 없는 인라인 개체 호스트는 현재 프레임이 줄을 구성한다.
fn no_ls_inline_object_host_fill(para: &Paragraph) -> bool {
    (para.line_segs.is_empty()
        && (supports_inline_picture_frame_controls(para) || supports_inline_note_host(para)))
        || super::inline_frame_admission::supports_uncached_inline_shape_host(para)
}

// Captioned pictures and floating controls have separate layout owners. A
// caption-free inline picture instead consumes a real slot in this text flow,
// including at the paragraph end and alongside another inline picture.
// 줄 폭을 바꾸지 않는 부동 그림·도형은 자기 상자만 따로 배치되므로 이 흐름의 슬롯을
// 소비하지 않는다 — 투영(`inline_frame_input::project`)도 인라인 크기가 없는 개체를 건너뛴다.
// 사양하면 같은 문단의 글자처럼 그림이 줄 높이를 잃는다(#8271).
fn supports_inline_picture_frame_controls(para: &Paragraph) -> bool {
    para.controls
        .iter()
        .any(|control| matches!(control, Control::Picture(picture) if picture.common.treat_as_char))
        && para.controls.iter().all(|control| match control {
            Control::Picture(picture) if picture.common.treat_as_char => picture.caption.is_none(),
            float if control_is_line_width_neutral_float_object(float) => true,
            shape if control_is_float_shape_beside_text(shape) => true,
            Control::Picture(_) => false,
            other => control_is_width_neutral_marker(other),
        })
}

// 양식만 있는 빈 문단도 그림과 같은 원시 인라인 슬롯을 프레임에 넘긴다.
// 떠 있는 양식이나 다른 개체의 배치 소유권은 기존 경로에 둔다.
pub(super) fn supports_inline_form_frame_controls(para: &Paragraph) -> bool {
    para.controls
        .iter()
        .any(|control| matches!(control, Control::Form(form) if form.common.treat_as_char))
        && para.controls.iter().all(|control| match control {
            Control::Form(form) => form.common.treat_as_char,
            other => control_is_width_neutral_marker(other),
        })
}

/// 글자 앞에 놓인 개체 가운데 원시 스트림에서 줄 내용 제어 문자가 앞선 개체.
///
/// [#8773] 필드 시작(누름틀 등)은 폭이 없어도 줄 안의 제어 문자다. 그 뒤에 남은 폭에
/// 들어가지 않는 개체가 오면 한/글은 필드 시작만 담은 첫 줄을 두고 개체를 다음 줄
/// (개체 원시 위치)에서 시작한다. 공개 결재문서 한/글 저장 사다리 26건이 모두 이 모양이다
/// (첫 줄 textpos 0, 표 줄 textpos 8). 앞에 아무 제어 문자도 없거나 구역·단 정의만 있으면
/// 개체는 첫 줄에 남는다 — 구역·단 정의는 줄 내용이 아니다. [#8684] 책갈피 등 다른 폭 없는
/// 확장 제어 문자도 같다([`control_is_line_content_marker`]).
fn field_led_leading_control(
    para: &Paragraph,
    occupied_controls: &[(usize, u32, i32, i32)],
) -> Option<(usize, u32, i32, i32)> {
    let mut leading = occupied_controls
        .iter()
        .copied()
        .filter(|(position, _, _, _)| *position == 0);
    let candidate = leading.next()?;
    if leading.next().is_some() {
        return None;
    }
    let marker_before = para
        .controls
        .iter()
        .zip(para.control_utf16_positions())
        .any(|(control, start)| control_is_line_content_marker(control) && start < candidate.1);
    marker_before.then_some(candidate)
}

/// 본문 뒤 남은 폭에 놓이지 않는 inline control은 별도 physical line을 가진다.
///
/// 종전 cell reflow는 text token만 줄바꿈한 뒤 첫 LineSeg를 표 높이만큼 키웠다.
/// 그 결과 분할로 폭이 좁아진 셀에서 `text + inline object`가 한 줄로 합쳐졌다.
/// 한컴은 control 위치부터 object 전용 LineSeg를 만들어 다음 physical line으로 보낸다
/// (#4138: 1×2 split 뒤 nested table/picture host). control 자체가 셀 폭을 넘거나,
/// control 앞의 실제 text 폭과 합쳐 현재 줄의 폭을 넘는 경우만 대상으로 한다.
/// 같은 줄에 들어가는 작은 object와 복수 control 문단의 기존 reflow는 건드리지 않는다.
///
/// 개체 앞뒤의 탭은 줄 채움과 같은 `tabs` 규칙으로 전진한다. 탭을 글자처럼 고정 폭으로 재면
/// 탭으로 오른쪽에 놓은 표가 줄에 들어가는데도 다음 줄로 밀린다.
///
/// 돌려주는 값은 (개체 글자 위치, 개체 원시 위치, 개체 줄 높이, 뒤 글자를 다음 줄로 넘기는지)다.
fn inline_control_requires_own_line(
    para: &Paragraph,
    occupied_controls: &[(usize, u32, i32, i32)],
    text_chars: &[char],
    line_breaks: &[LineBreakResult],
    available_width_px: f64,
    indent_px: f64,
    tabs: TabFill<'_>,
    reflow_is_first_line: bool,
    styles: &ResolvedStyleSet,
    space_metric: SpaceMetric,
) -> Option<(usize, u32, i32, bool)> {
    // 표가 둘 이상이면 표마다 줄이 달라질 수 있다. 줄 전체를 다시 나누는 쪽에 맡긴다.
    if tac_table_band_count(para).is_some_and(|tables| tables > 1) {
        return None;
    }
    let text_len = para.text.chars().count();
    let mut candidates = occupied_controls
        .iter()
        .copied()
        .filter(|(position, _, _, _)| *position > 0 && *position <= text_len);
    let (position, utf16_start, control_width, height) = match candidates.next() {
        Some(candidate) => {
            // 여러 inline control은 일반 placement가 순서를 보존해야 하므로 이 좁은
            // single-control 계약 밖이다.
            if candidates.next().is_some() {
                return None;
            }
            candidate
        }
        None => field_led_leading_control(para, occupied_controls)?,
    };

    // 같은 text offset에서 새 줄이 시작되면 control은 그 줄의 선두에 놓인다.
    // 그렇지 않으면 control 직전 text가 실제로 속한 줄을 선택한다. 마지막 글자
    // 뒤의 control은 마지막 text line에 속한다.
    let (line_idx, line) = line_breaks
        .iter()
        .enumerate()
        .find(|(_, line)| line.start_idx == position)
        .or_else(|| {
            line_breaks
                .iter()
                .enumerate()
                .rfind(|(_, line)| line.start_idx < position && position <= line.end_idx)
        })?;
    let is_first_line = reflow_is_first_line && line_idx == 0;
    let available_hwp = if indent_px > 0.0 && is_first_line {
        to_hwp((available_width_px - indent_px).max(1.0))
    } else if indent_px < 0.0 && !is_first_line {
        to_hwp((available_width_px + indent_px).max(1.0))
    } else {
        to_hwp(available_width_px)
    };
    let scope = ParagraphMetricScope::new(text_chars, styles)
        .with_space_metric(space_metric)
        .with_source_scalars(SourceScalars::of(para));
    let width_of = |range: Range<usize>| {
        let text: String = text_chars[range.clone()].iter().collect();
        to_hwp(measure_token_width(
            &scope,
            &text,
            range.start,
            &para.char_offsets,
            &para.char_shapes,
            styles,
            0,
            &[],
        ))
    };
    let auto_left_target =
        auto_left_tab_target(styles.para_styles.get(para.para_shape_id as usize));
    // 줄 안 위치 `start_hwp`에서 `range`를 놓은 뒤의 줄 안 위치.
    let advance = |start_hwp: i32, range: Range<usize>, first_line: bool| {
        let mut x = start_hwp;
        let mut run_start = range.start;
        for tab in range.clone().filter(|&i| text_chars[i] == '\t') {
            if run_start < tab {
                x += width_of(run_start..tab);
            }
            x = tabs.advance_hwp(x, first_line, None, auto_left_target);
            run_start = tab + 1;
        }
        if run_start < range.end {
            x += width_of(run_start..range.end);
        }
        x
    };
    let prefix_width = advance(0, line.start_idx..position, is_first_line);

    let tolerance_hwp = line_break_tolerance_hwp(available_hwp);
    if control_width <= available_hwp + tolerance_hwp
        && prefix_width + control_width <= available_hwp + tolerance_hwp
    {
        return None;
    }
    // 개체 줄은 첫 줄이 아니다. 개체 옆에 들어가지 않는 뒤 글자는 개체 줄 다음 줄에서
    // 시작한다. 줄 끝 공백은 줄을 넘기지 않는다.
    let row_hwp = if indent_px < 0.0 {
        to_hwp((available_width_px + indent_px).max(1.0))
    } else {
        to_hwp(available_width_px)
    };
    let suffix_end = (position..line.end_idx)
        .rfind(|&i| !text_chars[i].is_whitespace())
        .map_or(position, |i| i + 1);
    let suffix_row = suffix_end > position
        && advance(control_width, position..suffix_end, false)
            > row_hwp + line_break_tolerance_hwp(row_hwp);
    Some((position, utf16_start, height, suffix_row))
}

/// 글자처럼 취급 표가 놓인 줄의 글과 개체 폭의 합이 줄 폭을 넘는지 본다.
fn inline_table_row_overflows(
    para: &Paragraph,
    occupied_controls: &[(usize, u32, i32, i32)],
    text_chars: &[char],
    line_breaks: &[LineBreakResult],
    available_width_px: f64,
    indent_px: f64,
    styles: &ResolvedStyleSet,
    space_metric: SpaceMetric,
) -> bool {
    let tables = para
        .controls
        .iter()
        .zip(para.control_text_positions())
        .filter(
            |(control, _)| matches!(control, Control::Table(table) if table.common.treat_as_char),
        )
        .map(|(_, position)| position)
        .collect::<Vec<_>>();
    // 마지막 글자 뒤의 개체도 마지막 줄에 놓인다. 표가 하나이고 글 끝에 있으면 위의 개체 줄 판정이
    // 이미 다뤘다.
    let several = tables.len() > 1;
    let on_line = |line: &LineBreakResult, position: usize| {
        (line.start_idx..line.end_idx).contains(&position)
            || (several && position == text_chars.len() && line.end_idx == text_chars.len())
    };
    line_breaks.iter().enumerate().any(|(line_idx, line)| {
        if !tables.iter().any(|&position| on_line(line, position)) {
            return false;
        }
        // 줄 끝 공백은 줄을 넘기지 않는다.
        let text_end = (line.start_idx..line.end_idx)
            .rfind(|&index| !text_chars[index].is_whitespace())
            .map_or(line.start_idx, |index| index + 1);
        let scope = ParagraphMetricScope::new(text_chars, styles)
            .with_space_metric(space_metric)
            .with_source_scalars(SourceScalars::of(para));
        let text: String = text_chars[line.start_idx..text_end].iter().collect();
        let text_width = to_hwp(measure_token_width(
            &scope,
            &text,
            line.start_idx,
            &para.char_offsets,
            &para.char_shapes,
            styles,
            0,
            &[],
        ));
        let object_width: i32 = occupied_controls
            .iter()
            .filter(|(position, ..)| on_line(line, *position))
            .map(|(_, _, width, _)| width)
            .sum();
        let indent = if line_idx == 0 {
            indent_px.max(0.0)
        } else {
            (-indent_px).max(0.0)
        };
        let available = to_hwp((available_width_px - indent).max(1.0));
        text_width.saturating_add(object_width)
            > available.saturating_add(line_break_tolerance_hwp(available))
    })
}

fn char_index_to_utf16_offset(para: &Paragraph, char_index: usize) -> u32 {
    if let Some(offset) = para.char_offsets.get(char_index) {
        return *offset;
    }

    // char_offsets에는 visible text 앞의 control stream gap도 반영된다. 따라서
    // 끝의 빈 physical line(예: trailing Shift+Enter)을 단순 text 길이로 매핑하면
    // SectionDef/ColumnDef가 앞선 문단에서 21이어야 할 start가 5로 되돌아간다.
    // 마지막 visible char의 실제 stream offset을 기준으로 종단을 계산한다.
    // 탭은 한 scalar지만 PARA_TEXT에서 8유닛이다. 한 유닛만 더하면 문단 끝 뒤 줄 조각이
    // 탭 제어 문자 가운데서 시작하고, 한/글은 그 저장본을 손상된 문서로 보고 열지 않는다.
    para.char_offsets
        .last()
        .zip(para.text.chars().last())
        .map(|(offset, ch)| *offset + Paragraph::char_stream_len(ch))
        .unwrap_or_else(|| {
            // 합성 문단처럼 char_offsets가 비어 있으면 char_index(Unicode scalar
            // index)를 UTF-16 code-unit 위치로 직접 환산한다. 단순 `as u32`는
            // 보충 평면 문자를 1 unit으로 세어 후행 줄의 start를 당긴다.
            para.text
                .chars()
                .take(char_index)
                .map(Paragraph::char_stream_len)
                .sum()
        })
}

/// A physical line begins before the inline objects owned by its first scalar.
/// Visible character offsets point after their control gaps; publishing that
/// offset would leave a leading equation/picture owned by the preceding line.
fn line_start_utf16_offset(
    para: &Paragraph,
    char_index: usize,
    inline_controls: &[FlowInlineControl],
) -> u32 {
    // 개체 투영 입력(`inline_frame_input`)은 개체를 원시 위치의 U+FFFC 한 scalar로 싣는다.
    // 그 자리표가 문단의 마지막 scalar면 문단 끝은 개체 제어 문자 8유닛 뒤다.
    let end = (char_index > 0 && char_index == para.char_offsets.len())
        .then(|| para.char_offsets[char_index - 1])
        .filter(|&raw| {
            inline_controls.iter().any(|control| {
                control.char_position == char_index - 1 && control.utf16_position == raw
            })
        })
        .map_or_else(
            || char_index_to_utf16_offset(para, char_index),
            |raw| raw + CTRL_CHAR_CODE_UNITS,
        );
    inline_controls
        .iter()
        .filter(|control| control.char_position == char_index)
        .map(|control| control.utf16_position)
        .fold(end, u32::min)
}

/// 저장된 줄이 없는 문서를 다른 형식에 전달할 때 실제 조판 줄의 UTF-16 시작을 사용한다.
pub(crate) fn composed_line_text_starts(
    para: &Paragraph,
    char_starts: impl Iterator<Item = usize>,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Vec<u32> {
    let controls = flow_inline_controls_with_tac_tables(para, styles, dpi);
    char_starts
        .enumerate()
        .map(|(index, char_start)| {
            if index == 0 {
                0
            } else {
                line_start_utf16_offset(para, char_start, &controls)
            }
        })
        .collect()
}

/// `baseline_distance` from a row's height — the one expression, so the frame
/// and the edit path cannot publish different baselines for the same paragraph.
///
/// They did: `frame_metrics_for_line` rounded while `make_line_seg` truncated,
/// and `make_line_seg`'s output is written to the file. Any half-point font
/// size split them — 10.5pt gives `1050 * 0.85 = 892.5`, so one published 893
/// and the other 892.
pub(super) fn baseline_distance_hwp(line_height_hwp: i32) -> i32 {
    (line_height_hwp as f64 * 0.85).round() as i32
}

/// 재조판한 줄의 `baseline_distance` 를 문단 세로 정렬점(HWP 5.0 표 44)으로 발행한다.
///
/// 한컴은 세로 정렬이 글꼴 기준(0)이 아니면 기준선 거리 자리에 그 정렬점을 저장한다 —
/// 줄의 글자 높이에서 위 0, 가운데 절반(내림), 아래 전체. 공개 표본 1,205개의 저장 줄
/// 55,800여 개가 개체 유무와 관계없이 이 규칙을 따른다(예외는 표본 한 개의 빈 문단뿐).
/// 줄 구성은 글꼴 기준선으로 계산하므로 저장 직전 이 자리에서 바꾼다. 렌더러는 저장 줄과
/// 같은 값을 받으므로, 편집한 문단과 편집하지 않은 문단이 같은 경로로 그려진다.
pub(super) fn publish_vertical_alignment_baselines(
    para: &mut Paragraph,
    styles: &ResolvedStyleSet,
) {
    let alignment = styles
        .para_styles
        .get(para.para_shape_id as usize)
        .map_or(0, |style| style.vertical_alignment);
    if alignment == 0 {
        return;
    }
    // 기준선만 바꾼다. 줄 경계와 함께 발행된 공백 규칙·출처 표시는 그대로 둔다.
    for row in &mut para.line_segs {
        row.baseline_distance = match alignment {
            1 => 0,
            2 => row.text_height / 2,
            _ => row.text_height,
        };
    }
}

/// 셀 폭 변경 후 확정한 원시 줄 소유에서 수식의 물리 메트릭을 발행한다.
/// 공백 scalar의 줄 끝 제외와 원시 수식 슬롯의 줄 소유는 다르다. paint와 같은
/// 슬롯 질의를 사용하며, affectLineSpacing은 개체 높이를 퍼센트 간격의 기준으로 삼는다.
fn apply_reflowed_equation_row_metrics(
    para: &Paragraph,
    segments: &mut [LineSeg],
    styles: &ResolvedStyleSet,
    spacing_type: LineSpacingType,
    spacing_value: f64,
    dpi: f64,
) {
    let mut equations = vec![Vec::new(); segments.len()];
    let mut object_ascents = vec![0; segments.len()];
    for (ci, control) in para.controls.iter().enumerate() {
        let equation = match control {
            Control::Equation(equation) if equation.common.treat_as_char => Some(equation),
            Control::Equation(_) => continue,
            _ => None,
        };
        let object_height = match equation {
            Some(_) => None,
            None => match inline_control_occupied_size_hwp(control, styles, dpi) {
                Some((_, height)) => Some(height),
                None => continue,
            },
        };
        if let Some(line) = super::control_slot_line_index_with_starts(
            para,
            ci,
            segments.iter().map(|seg| seg.text_start),
        ) {
            if let Some(equation) = equation {
                equations[line].push(equation.as_ref());
            }
            if let Some(height) = object_height {
                object_ascents[line] = object_ascents[line].max(baseline_distance_hwp(height));
            }
        }
    }
    let chars: Vec<_> = para.text.chars().collect();
    for line in 0..segments.len() {
        if equations[line].is_empty() {
            continue;
        }
        let start = segments[line].text_start;
        let end = segments
            .get(line + 1)
            .map_or(u32::MAX, |seg| seg.text_start);
        let mut text_baseline = 0;
        let mut spacing_height = 0;
        for (index, ch) in chars.iter().enumerate() {
            let offset = char_index_to_utf16_offset(para, index);
            if offset < start || offset >= end || *ch == '\u{fffc}' {
                continue;
            }
            let shape = find_active_char_shape(&para.char_shapes, offset);
            let height = font_size_to_line_height(token_line_font_size(styles, shape), dpi);
            spacing_height = spacing_height.max(height);
            if ch.is_whitespace() || ch.is_control() {
                continue;
            }
            text_baseline = text_baseline.max(baseline_distance_hwp(height));
        }
        if spacing_height == 0 {
            spacing_height =
                font_size_to_line_height(paragraph_font_size_px(para, styles).unwrap_or(12.0), dpi);
        }
        let mut equation_baseline = 0;
        let mut affects_spacing = false;
        let seg = &mut segments[line];
        for equation in &equations[line] {
            let (_, height, baseline) = crate::renderer::equation::flow_metrics_hwp(equation);
            let height = height as i32;
            seg.line_height = seg.line_height.max(height);
            seg.text_height = seg.text_height.max(height);
            equation_baseline = equation_baseline.max(baseline);
            if equation.common.affect_line_spacing {
                affects_spacing = true;
                // 같은 줄의 큰 수식이 간격 계산에서 제외돼 있으면 작은 참여
                // 수식 때문에 그 높이까지 간격 기준으로 승격하지 않는다.
                // 줄의 점유 높이·기준선과 간격에 참여하는 높이는 다른 값이다.
                spacing_height = spacing_height.max(height);
            }
        }
        if equation_baseline > 0 {
            seg.baseline_distance = text_baseline
                .max(equation_baseline)
                .max(object_ascents[line]);
        }
        if affects_spacing {
            seg.line_spacing =
                compute_line_spacing_hwp(spacing_type, spacing_value, spacing_height, dpi);
        }
    }
}

/// 줄 높이는 가장 높은 개체가, 기준선은 기준선 위로 가장 많이 올라가는 개체가 정한다. 둘은 다른
/// 개체일 수 있다 — 분수 수식은 높지만 기준선 아래가 길고, 그보다 낮은 표·그림이 위로 더 올라간다.
pub(super) fn apply_inline_control_line_height(seg: &mut LineSeg, height_hwp: i32) {
    let baseline = seg.baseline_distance;
    if height_hwp > seg.line_height {
        set_inline_control_line_height(seg, height_hwp);
    }
    if height_hwp > 0 {
        seg.baseline_distance = baseline.max(baseline_distance_hwp(height_hwp));
    }
}

pub(super) fn set_inline_control_line_height(seg: &mut LineSeg, height_hwp: i32) {
    seg.line_height = height_hwp;
    seg.text_height = height_hwp;
    seg.baseline_distance = baseline_distance_hwp(height_hwp);
}

fn apply_inline_control_frame_height(
    metrics: &mut FrameRowMetrics,
    height_hwp: i32,
    ascent_hwp: i32,
) {
    if height_hwp > metrics.line_height {
        metrics.line_height = height_hwp;
        metrics.text_height = height_hwp;
        metrics.baseline_distance = ascent_hwp;
    }
}

/// 글자 테두리가 점유하는 위·아래 두께는 글자 크기에 따른 간격의 기준이다.
/// 인쇄 장치 격자에 맞춰 그리는 펜 폭과 구별한다. 한컴 저장 줄에서
/// 10pt의 text_height는 상하 실선 0.10mm일 때 1056, 0.12mm일 때 1066이다.
/// 확인하지 않은 선 조합·호환 모드의 줄 계산은 유지한다.
pub(super) fn bordered_char_extent_px(
    style: &crate::renderer::style_resolver::ResolvedCharStyle,
    styles: &ResolvedStyleSet,
    spacing: LineSpacingType,
    dpi: f64,
) -> Option<f64> {
    let edge = character_border_edge_hu(style, styles, spacing)?;
    Some(style.font_size + hwpunit_to_px(2 * edge, dpi))
}

/// 위·아래가 같은 단일 실선일 때 한쪽의 점유 두께다.
pub(super) fn character_border_edge_hu(
    style: &crate::renderer::style_resolver::ResolvedCharStyle,
    styles: &ResolvedStyleSet,
    spacing: LineSpacingType,
) -> Option<i32> {
    use crate::model::style::BorderLineType;
    if spacing != LineSpacingType::Percent
        || styles.word_compat_target
        || styles.hwp3_variant
        || style.font_size <= 0.0
    {
        return None;
    }
    let index = usize::from(style.border_fill_id.checked_sub(1)?);
    let [_, _, top, bottom] = &styles.border_styles.get(index)?.borders;
    if top.line_type != BorderLineType::Solid
        || bottom.line_type != BorderLineType::Solid
        || top.width != bottom.width
    {
        return None;
    }
    match top.width {
        0 => Some(28),
        1 => Some(33),
        _ => None,
    }
}

/// 인라인 개체 없는 빈 문단도 끝 표지의 글자 모양을 가진다.
/// 저장 줄이 없을 때만 측정·배치·재조판에 같은 점유 높이와 간격을 공급한다.
pub(crate) fn unstored_bordered_empty_row(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<FrameRowMetrics> {
    if !para.text.is_empty() {
        return None;
    }
    unstored_bordered_char_frame(para, styles, dpi)
}

/// 단일 글자 모양의 일반 줄과 빈 문단 끝 표지는 같은 상하 글자 테두리를 갖는다.
/// 명목 높이와 기준선은 그대로 두고 글자 상자와 비율 간격에만 점유를 싣는다.
/// 저장한 줄의 간격이나 다른 글자·개체가 함께 점유하는 줄은 덮어쓰지 않는다.
fn unstored_bordered_char_frame(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<FrameRowMetrics> {
    if !para.controls.is_empty()
        || para.char_count == 0
        || para.source_line_seg_vertical_pos.is_some()
        || (!para.text.is_empty()
            && (para.char_shapes.len() != 1
                || !crate::renderer::para_has_no_stored_line_segs(para)))
    {
        return None;
    }
    let ps = styles.para_styles.get(para.para_shape_id as usize)?;
    let id = para
        .char_shape_id_at(0)
        .or_else(|| para.char_shapes.first().map(|s| s.char_shape_id))?;
    let style = styles.char_styles.get(id as usize)?;
    let extent = bordered_char_extent_px(style, styles, ps.line_spacing_type, dpi)?;
    let mut frame = frame_metrics_for_line(
        style.font_size,
        style.font_size,
        ps.line_spacing_type,
        ps.line_spacing,
        dpi,
    );
    frame.text_height = font_size_to_line_height(extent, dpi);
    frame.line_spacing = compute_line_spacing_hwp(
        ps.line_spacing_type,
        ps.line_spacing,
        frame.text_height,
        dpi,
    );
    match para.line_segs.as_slice() {
        [] => Some(frame),
        [row] if row.text_height == frame.text_height && row.line_spacing == frame.line_spacing => {
            Some(frame)
        }
        _ => None,
    }
}

pub(crate) fn frame_metrics_for_line(
    max_font_size: f64,
    fallback_font_size: f64,
    line_spacing_type: LineSpacingType,
    line_spacing_value: f64,
    dpi: f64,
) -> FrameRowMetrics {
    let font_size = if max_font_size > 0.0 {
        max_font_size
    } else {
        fallback_font_size
    };
    let line_height = font_size_to_line_height(font_size, dpi).max(1);
    FrameRowMetrics {
        vertical_pos: 0,
        line_height,
        text_height: line_height,
        baseline_distance: baseline_distance_hwp(line_height),
        line_spacing: compute_line_spacing_hwp(
            line_spacing_type,
            line_spacing_value,
            line_height,
            dpi,
        ),
    }
}

/// [#7490] 새로 조판한 줄에 한글처럼 `TAG_INDENTATION`(bit 20)을 단다.
///
/// 들여쓰기는 첫 줄에, 내어쓰기는 둘째 줄부터 적용된다(한글 저장본의 줄별 기록과
/// 같다). 렌더러는 이 비트가 꺼진 저장 줄에 들여쓰기를 얹지 않으므로(#6190), 비운 채
/// 발행하면 편집한 문단의 들여쓰기·내어쓰기가 그려지지 않는다.
///
/// 기준은 문단 모양의 `indent` 다. 렌더러가 비트를 보고 얹는 값이 이것이므로, 조판용
/// 지역 `indent_px` 를 넘겨받지 않는다. 유효한 한글 기록(`stored`)이 이 규칙과
/// 다르면 기록을 따른다.
/// - 들여쓰기가 있는데 저장 줄의 비트가 모두 꺼져 있으면, 한글이 이 문단에 들여쓰기를
///   적용하지 않은 것이다(#6190 표본). 새 줄도 끈다. 내어쓰기는 둘째 줄이 있어야 이
///   기록을 읽는다. 들여쓰기를 바꾼 문단은 [`restamp_indentation`] 이 기록을 먼저 고친다.
/// - 들여쓰기가 0 인 문단 머리(글머리표·번호·개요) 문단은 한글이 둘째 줄부터 비트를
///   켠다. 저장 줄의 둘째 줄 이후 비트를 잇는다.
fn mark_indented_lines(
    lines: &mut [LineSeg],
    first_line_index: usize,
    para_style: Option<&ResolvedParaStyle>,
    stored: &[LineSeg],
    line_width_hwp: i32,
) {
    stamp_indentation(
        lines,
        first_line_index,
        reflow_indentation_pattern(para_style, stored, line_width_hwp),
    );
    stamp_paragraph_head(lines, first_line_index, para_style);
}

/// 새로 조판한 줄에 한글처럼 `TAG_PARAGRAPH_HEAD`(bit 21)를 단다.
///
/// 한/글(12.30 Mac)은 문단 머리(글머리표·그림 글머리표·번호·개요)가 있는 문단의 첫 줄에만
/// 이 비트를 켜고, 둘째 줄 이후와 머리를 끈 문단에서는 끈다(HWP `PARA_LINE_SEG`·HWPX
/// `flags` 모두). 비트가 꺼진 글머리표 문단은 한/글이 글머리표를 그리지 않는다.
fn stamp_paragraph_head(
    lines: &mut [LineSeg],
    first_line_index: usize,
    para_style: Option<&ResolvedParaStyle>,
) {
    let head = paragraph_has_head(para_style);
    for (line_index, line) in (first_line_index..).zip(lines.iter_mut()) {
        if head && line_index == 0 {
            line.tag |= LineSeg::TAG_PARAGRAPH_HEAD;
        } else {
            line.tag &= !LineSeg::TAG_PARAGRAPH_HEAD;
        }
    }
}

fn paragraph_has_head(para_style: Option<&ResolvedParaStyle>) -> bool {
    para_style.is_some_and(|style| style.head_type != HeadType::None)
}

/// 재조판이 발행할 줄별 들여쓰기 기록. 개체의 줄 폭 판정도 같은 기록을 소비한다.
///
/// [#7816] 줄 폭(`line_width_hwp`, 문단 여백을 뺀 상자)에서 들여쓰기를 빼고 남는 폭이
/// 모자라면([`indent_leaves_line_room_hwp`]) 들여쓰기를 버린다. 한/글 저장 줄의 기록이
/// 있으면 그 기록이 같은 판정의 결과이므로 먼저 따른다.
fn reflow_indentation_pattern(
    para_style: Option<&ResolvedParaStyle>,
    stored: &[LineSeg],
    line_width_hwp: i32,
) -> (bool, bool) {
    let indent = para_style.map_or(0.0, |style| style.indent);
    if stored_rows_suppress_indentation(stored, indent) {
        (false, false)
    } else if indent == 0.0 && para_style.is_some_and(|style| style.head_type != HeadType::None) {
        let hancom_record = stored
            .iter()
            .all(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0);
        let continuation_indented = stored
            .iter()
            .skip(1)
            .any(|line| line.tag & LineSeg::TAG_INDENTATION != 0);
        // A merge retains only the host's first line. Its saved paragraph head
        // still owns the hanging indent when reflow creates continuation lines.
        // A multi-line source with explicit cleared continuation flags remains
        // authoritative.
        let head_only = stored.len() == 1 && stored[0].tag & LineSeg::TAG_PARAGRAPH_HEAD != 0;
        (false, hancom_record && (continuation_indented || head_only))
    } else if !indent_leaves_line_room_hwp(to_hwp(indent), line_width_hwp) {
        (false, false)
    } else {
        (indent > 0.0, indent < 0.0)
    }
}

fn stored_rows_suppress_indentation(stored: &[LineSeg], indent: f64) -> bool {
    !stored.is_empty()
        && (indent > 0.0 || (indent < 0.0 && stored.len() > 1))
        && stored.iter().all(|line| {
            line.tag & (LineSeg::TAG_IMPLEMENTATION_PROPERTY | LineSeg::TAG_INDENTATION) == 0
        })
}

/// [#7490] 문단 모양이 바뀌어 들여쓰기가 달라졌으면 저장 줄의 bit 20 을 새 들여쓰기로
/// 다시 단다.
///
/// 저장 줄의 비트는 그 줄을 조판할 때의 들여쓰기 기록이다. 옛 기록(모두 꺼짐)을 두면
/// 다음 재조판이 이를 "들여쓰기를 적용하지 않은 문단"으로 읽어 새 들여쓰기를 버린다.
pub(crate) fn restamp_indentation(lines: &mut [LineSeg], old_indent: i32, new_indent: i32) {
    if old_indent != new_indent {
        stamp_indentation(lines, 0, (new_indent > 0, new_indent < 0));
    }
}

/// 첫 줄과 둘째 줄 이후에 각각 bit 20 을 켜거나 끈다.
fn stamp_indentation(lines: &mut [LineSeg], first_line_index: usize, (first, rest): (bool, bool)) {
    for (line_index, line) in (first_line_index..).zip(lines.iter_mut()) {
        if (line_index == 0 && first) || (line_index > 0 && rest) {
            line.tag |= LineSeg::TAG_INDENTATION;
        } else {
            line.tag &= !LineSeg::TAG_INDENTATION;
        }
    }
}

fn apply_resolved_field_tokens(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    inline: &[FlowInlineControl],
    tokens: &mut Vec<BreakToken>,
) {
    match apply_resolved_field_tokens_with_storage(
        para,
        styles,
        inline,
        tokens,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

fn apply_resolved_field_tokens_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    inline: &[FlowInlineControl],
    tokens: &mut Vec<BreakToken>,
    storage: &S,
) -> Result<(), S::Error> {
    {
        if para.layout_field_values.is_empty() {
            return Ok(());
        }
        let mut resolved = Vec::new();
        for token in tokens.drain(..) {
            let field = match &token {
                BreakToken::Space { idx, .. } => Some(*idx),
                BreakToken::Text {
                    start_idx, end_idx, ..
                } if *end_idx == *start_idx + 1 => Some(*start_idx),
                _ => None,
            }
            .and_then(|position| {
                super::resolved_fields::token_width(para, position, styles).map(|(width, size)| {
                    (
                        position,
                        width + inline_width_px_at(inline, position, styles),
                        size,
                    )
                })
            });
            if let Some((position, width, size)) = field {
                storage.push(
                    &mut resolved,
                    BreakToken::Text {
                        start_idx: position,
                        end_idx: position + 1,
                        base_width: width,
                        width,
                        max_font_size: size,
                        base_char_widths: storage.collect([width])?,
                        char_widths: storage.collect([width])?,
                    },
                )?;
            } else {
                storage.push(&mut resolved, token)?;
            }
        }
        *tokens = resolved;
    };
    Ok(())
}

/// Lay out the small scalar/Picture-band paragraph subset through a
/// caller-owned physical frame.
///
/// Every interval returned by one carve belongs to the same physical row. The
/// cursor continues from left to right and the frame does not advance until
/// that complete row has been committed.
pub(crate) fn layout_paragraph_in_frame(
    para: &Paragraph,
    frame: &mut LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<Vec<LineSeg>> {
    layout_paragraph_in_frame_impl(para, frame, styles, dpi, true, 0, FramePurpose::Body)
}

pub(crate) fn layout_paragraph_in_frame_with_storage<S: Storage>(
    para: &Paragraph,
    frame: &mut LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<Option<Vec<LineSeg>>, S::Error> {
    try_layout_paragraph_in_frame_impl(
        para,
        frame,
        styles,
        dpi,
        true,
        FrameStart::Scalar(0),
        FramePurpose::Body,
        storage,
    )
}

/// 번호 문단 첫 줄의 미주 참조와 글자처럼 취급 수식은 같은 인라인 폭을 소비한다.
pub(super) fn supports_numbered_note_text_frame(para: &Paragraph) -> bool {
    let positions = para.control_text_positions();
    let mut leading_note = false;
    for (index, control) in para.controls.iter().enumerate() {
        match control {
            Control::Endnote(_) if positions.get(index) == Some(&0) => leading_note = true,
            Control::Equation(equation) if equation.common.treat_as_char => {}
            other if control_is_width_neutral_marker(other) => {}
            _ => return false,
        }
    }
    leading_note && !para.text.is_empty()
}

pub(super) fn layout_numbered_note_in_frame_with_storage<S: Storage>(
    para: &Paragraph,
    frame: &mut LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<Option<Vec<LineSeg>>, S::Error> {
    try_layout_paragraph_in_frame_impl(
        para,
        frame,
        styles,
        dpi,
        true,
        FrameStart::Scalar(0),
        FramePurpose::StoredNumberedNoteReflow,
        storage,
    )
}

/// 일반 본문 수용 조건을 유지하고 원본 선두 번호와 그림 앵커만 조회한다.
pub(crate) fn layout_picture_anchor_in_frame(
    para: &Paragraph,
    frame: &mut LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<Vec<LineSeg>> {
    layout_paragraph_in_frame_impl(
        para,
        frame,
        styles,
        dpi,
        true,
        0,
        FramePurpose::PictureAnchor,
    )
}

fn layout_paragraph_in_frame_impl(
    para: &Paragraph,
    frame: &mut LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    allow_kerning: bool,
    start_char: usize,
    purpose: FramePurpose,
) -> Option<Vec<LineSeg>> {
    match try_layout_paragraph_in_frame_impl(
        para,
        frame,
        styles,
        dpi,
        allow_kerning,
        FrameStart::Scalar(start_char),
        purpose,
        &Unbounded,
    ) {
        Ok(lines) => lines,
        Err(never) => match never {},
    }
}

/// 채움 시작은 원본 UTF-16 슬롯과 투영 후 scalar 인덱스를 구분한다.
#[derive(Clone, Copy)]
enum FrameStart {
    Scalar(usize),
    SourceUtf16(u32),
}

/// "한 줄로 입력" 문단의 줄 채움 폭. 어떤 글도 넘지 않을 만큼 크고 HWPUNIT 환산에서 넘치지 않는다.
const UNBROKEN_LINE_WIDTH_PX: f64 = 1.0e6;

pub(super) fn stored_rows_match_without_footnote_advances<S: Storage>(
    para: &Paragraph,
    frame: &LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<bool, S::Error> {
    let mut trial = crate::storage::try_clone(frame, storage)?;
    let rows = try_layout_paragraph_in_frame_impl(
        para,
        &mut trial,
        styles,
        dpi,
        true,
        FrameStart::Scalar(0),
        FramePurpose::VerifyUnmeasuredFootnotes,
        storage,
    )?;
    Ok(rows.is_some_and(|rows| {
        let extent = |line: &LineSeg| {
            (
                line.column_start,
                line.segment_width,
                line.tag & LineSeg::TAG_INDENTATION,
            )
        };
        rows.len() == para.line_segs.len()
            && rows.iter().zip(&para.line_segs).all(|(computed, stored)| {
                computed.text_start == para.line_seg_text_start_of(stored.text_start)
                    && extent(computed) == extent(stored)
            })
    }))
}

fn try_layout_paragraph_in_frame_impl<S: Storage>(
    para: &Paragraph,
    frame: &mut LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    allow_kerning: bool,
    start: FrameStart,
    purpose: FramePurpose,
    storage: &S,
) -> Result<Option<Vec<LineSeg>>, S::Error> {
    // [#6102] 폭-중립 자리차지 표 host 도 fill 대상 — 표는 줄 폭을 소비하지
    // 않으므로(자기 레이아웃 소유자가 따로 배치) 텍스트만 재래핑하면 된다.
    // [#7160] 저장 줄이 없는 글자처럼 취급 표 host 는 이 채움이 유일한 소유자다.
    let supported = match purpose {
        FramePurpose::Body
        | FramePurpose::StoredMarkerTailReflow
        | FramePurpose::VerifyUnmeasuredFootnotes => {
            supports_picture_band_frame_controls(para)
                || supports_cached_body_frame_controls(para)
                || supports_inline_form_frame_controls(para)
                || (para.line_segs.is_empty() && supports_tac_table_band_frame_controls(para))
                || (para.line_segs.is_empty() && supports_overlay_table_frame_controls(para))
                || supports_overlay_shape_frame_controls(para)
                || supports_topbottom_object_frame_controls(para)
                || no_ls_inline_object_host_fill(para)
        }
        FramePurpose::EditedInlineTable => has_inline_table_beside_width_neutral_floats(para),
        FramePurpose::PictureAnchor => picture_anchor_projection::admits(para),
        FramePurpose::StoredNumberedNoteReflow => supports_numbered_note_text_frame(para),
    };
    if !supported {
        return Ok(None);
    }

    let source_start_utf16 = match start {
        FrameStart::Scalar(0) => 0,
        FrameStart::Scalar(index) => char_index_to_utf16_offset(para, index),
        FrameStart::SourceUtf16(offset) => offset,
    };
    let fills_inline_tables = para.line_segs.is_empty()
        && (purpose == FramePurpose::EditedInlineTable
            || supports_tac_table_band_frame_controls(para));
    let projected = if (para.line_segs.is_empty()
        && (fills_inline_tables || supports_inline_form_frame_controls(para)))
        || no_ls_inline_object_host_fill(para)
        || remeasured_equation_start_row(para).is_some()
    {
        // 종단 수식도 실제 폭을 가진 토큰이다. 원문에 없는 마커는 이 입력에만 투영한다.
        inline_frame_input::project_with_storage(para, styles, dpi, storage)?
    } else {
        None
    };
    let para = projected.as_ref().map_or(para, |(input, _)| input);
    let start_char = match (start, projected.as_ref()) {
        (FrameStart::Scalar(index), None) => index,
        _ => para
            .char_offsets
            .partition_point(|offset| *offset < source_start_utf16),
    };
    let mut text_chars = storage.collect(styles.body_chars(&para.text))?;
    // 필드는 공백을 건너뛰는 줄 경계가 아닌 원자 토큰이다. 토큰화 전용
    // 필드 마커로 투영하며 원문과 모델 축은 바꾸지 않는다.
    for (position, _) in &para.layout_field_values {
        if let Some(character) = text_chars.get_mut(*position) {
            *character = '\u{0015}';
        }
    }

    // 문단 끝의 빈 run도 마지막 물리 줄의 글자 상자를 소유한다. 가시 글자와
    // 별개인 종단 CharShapeRef를 보존해야 줄 높이·간격·베이스라인을 프레임의
    // 공통 결과로 게시할 수 있다. 앞선 줄이나 개체 마커의 글꼴에는 적용하지 않는다.
    let paragraph_end_font_size = para
        .char_shapes
        .iter()
        .find(|shape| shape.start_pos == para.char_count.saturating_sub(1))
        .and_then(|shape| styles.char_styles.get(shape.char_shape_id as usize))
        .map_or(0.0, |style| style.font_size);
    let para_style = styles.para_styles.get(para.para_shape_id as usize);
    // [#7418·#7436] 목록 마커(글머리표·번호)는 줄 앞을 차지한다. 배치가 마커 기하만큼
    // 줄 시작을 옮기고 가용폭을 줄이므로 채움도 각 행의 첫 구간에서 같은 상자로 줄을 나눈다
    // (`ListMarkerGeometry::breaker_box`). 게시하는 행 기하(구간)는 마커를 포함한 그대로다 —
    // 한/글 저장 행도 마커 자리부터 시작한다.
    let frame_width_hwp = frame.horizontal.end.saturating_sub(frame.horizontal.start);
    let indentation_pattern =
        reflow_indentation_pattern(para_style, &para.line_segs, frame_width_hwp);
    let indent_px = if indentation_pattern == (false, false) {
        0.0
    } else {
        para_style.map_or(0.0, |style| style.indent)
    };
    // 저장 기록이 끄는 것은 문단 들여쓰기뿐이다. 마커의 첫/후속 줄 차이는 유지한다.
    let (marker_hang_px, indent_px) = list_marker_breaker_box(para, styles, indent_px);
    let marker_font_size = list_marker_metrics::include_marker(para, styles, true, 0.0);
    let mut tab_fill = TabFill::for_paragraph(
        para_style,
        indent_px,
        crate::renderer::hwpunit_to_px(
            frame.horizontal.end.saturating_sub(frame.horizontal.start),
            dpi,
        ),
    );
    tab_fill.default_width_px = styles.default_tab_width(tab_fill.default_width_px);
    tab_fill.stop_overflow_wraps = !styles.word_compat_target;
    let english_break_unit = para_style
        .map(|style| style.english_break_unit)
        .unwrap_or(0);
    let korean_break_unit = para_style.map(|style| style.korean_break_unit).unwrap_or(0);
    let condense_min_space = para_style
        .map(|style| style.condense_min_space)
        .unwrap_or(0);
    let line_spacing_type = para_style
        .map(|style| style.line_spacing_type)
        .unwrap_or(LineSpacingType::Percent);
    let line_spacing_value = para_style.map(|style| style.line_spacing).unwrap_or(160.0);
    // Keep Equation width and height ownership with the current scalar
    // `FlowInlineControl` path. A non-TAC Picture deliberately contributes no
    // inline token: it is represented by the caller's exclusion instead.
    let mut inline_controls = if purpose == FramePurpose::VerifyUnmeasuredFootnotes {
        inline_control_flow::measured_flow_controls(para, styles, storage, false)?
    } else if let Some((_, controls)) = projected.as_ref() {
        storage.copy_slice(controls)?
    } else if fills_inline_tables {
        // [#7160] 저장 줄이 없는 TAC 표 host 는 표 폭까지 줄 경계 판정에 넣는다.
        flow_inline_controls_with_tac_tables_with_storage(para, styles, dpi, storage)?
    } else {
        flow_inline_controls_with_storage(para, styles, storage)?
    };
    if matches!(
        purpose,
        FramePurpose::PictureAnchor | FramePurpose::StoredNumberedNoteReflow
    ) {
        let prefix = crate::renderer::layout::leading_endnote_prefix_geometry(para, styles, 0);
        if prefix.advance > 0.0 && prefix.height > 0.0 {
            if std::env::var_os("RHWP_PICTURE_ANCHOR_DEBUG").is_some() {
                eprintln!(
                    "PICTURE_ANCHOR_PREFIX advance={:.4} height={:.4} baseline={:.4}",
                    prefix.advance, prefix.height, prefix.baseline,
                );
            }
            // 표시가 전진시키는 첫 본문의 원점을 동일한 inline 채움에 연결한다.
            // 원본 scalar/control offset을 바꾸거나 번호를 문서에 삽입하지 않는다.
            storage.reserve(&mut inline_controls, 1)?;
            inline_controls.push(FlowInlineControl {
                char_position: 0,
                utf16_position: 0,
                width_hwp: px_to_hwpunit(prefix.advance, dpi),
                height_hwp: px_to_hwpunit(prefix.height, dpi),
                baseline_distance_hwp: Some(px_to_hwpunit(prefix.baseline, dpi)),
                spacing_height_hwp: None,
            });
            storage.bytes(std::mem::size_of_val(inline_controls.as_slice()))?;
            inline_controls.sort_by_key(|control| control.char_position);
        }
    }
    // [#3128] 프레임이 들여쓰기 추적을 잃던 자리. 종전에는 여기서 `false` 를 박아
    // 두어, 저장 `LINE_SEG` 가 없는 들여쓴 셀 문단도 글꼴 고유 공백 폭으로 쟀다.
    // 실측: `76076_regulatory_analysis.hwp` 에서 이 술어를 만족하는 문단이 74 개고,
    // 그 전부가 이 경로로 들어온다.
    let space_metric =
        if super::missing_lineseg_indented_cell_has_uniform_metrics_with_tracking(para, styles) {
            SpaceMetric::HalfCell
        } else if frame.kopub_justified_space
            && para_style.is_some_and(|style| style.alignment == Alignment::Justify)
        {
            SpaceMetric::KoPubJustified
        } else {
            SpaceMetric::Stored
        };
    let mut tokens = try_tokenize_paragraph_with_regenerated_space_metric(
        &text_chars,
        &para.char_offsets,
        &para.char_shapes,
        styles,
        english_break_unit,
        korean_break_unit,
        space_metric,
        &inline_controls,
        para.control_mask & (1 << 0x18) != 0,
        SourceScalars::of(para),
        storage,
    )?;
    apply_resolved_field_tokens_with_storage(para, styles, &inline_controls, &mut tokens, storage)?;
    apply_auto_left_tab_targets(&mut tokens, para_style);
    let prepared_kerning = allow_kerning
        .then(|| {
            prepare_paragraph_kerning(para, &text_chars, styles, space_metric, &inline_controls)
        })
        .flatten()
        .and_then(|prepared| {
            apply_paragraph_kerning_to_tokens(&mut tokens, &prepared.measurement).map(|_| prepared)
        });
    let mut kerning_transaction = prepared_kerning
        .as_ref()
        .map(|prepared| prepared.context.layout_session());
    let mut kerning_break_session = prepared_kerning.as_ref().and_then(|prepared| {
        crate::renderer::kerning::KerningParagraphBreakSession::new(
            &para.text,
            &prepared.scalar_styles,
            &prepared.hard_boundaries,
            &prepared.measurement,
            kerning_transaction.as_mut()?,
        )
        .ok()
    });
    // 양쪽정렬의 마지막 가시 줄은 공백 분배 대상이 아니다. 들여쓴 셀의
    // 중간 줄은 기존 반각 채움을 유지하고, 남은 문단 전체가 현재 구간에
    // 들어가는 마지막 줄만 글꼴 공백으로 확정한다. 첫 줄에만 한정하면
    // 다줄 문단 끝의 불필요한 줄바꿈과 다음 페이지 밀림이 남는다.
    // 커닝은 별도 paragraph transaction이 폭을 소유하므로 그 경로는 유지한다.
    let terminal_tokens = (space_metric == SpaceMetric::HalfCell
        && prepared_kerning.is_none()
        && para_style
            .is_some_and(|style| style.alignment == crate::model::style::Alignment::Justify))
    .then(|| {
        let mut tokens = try_tokenize_paragraph_with_regenerated_space_metric(
            &text_chars,
            &para.char_offsets,
            &para.char_shapes,
            styles,
            english_break_unit,
            korean_break_unit,
            SpaceMetric::Stored,
            &inline_controls,
            para.control_mask & (1 << 0x18) != 0,
            SourceScalars::of(para),
            storage,
        )?;
        apply_resolved_field_tokens_with_storage(
            para,
            styles,
            &inline_controls,
            &mut tokens,
            storage,
        )?;
        apply_auto_left_tab_targets(&mut tokens, para_style);
        Ok(tokens)
    })
    .transpose()?;
    let gaps = paragraph_gaps(para, &text_chars, styles, storage)?;
    let mut letter_spacing_px =
        try_resolved_paragraph_letter_spacing(para, &text_chars, styles, space_metric, storage)?;
    if projected.is_some() {
        for control in &inline_controls {
            letter_spacing_px[control.char_position] = 0.0;
        }
    }
    // 글자 토큰은 크기 0 을 대체 크기(12px)로 세므로, 모든 글자가 크기 0 인 문단은
    // 줄의 글자 높이를 0 으로 되돌린다(한컴: 이 문단은 줄간격 설정만 남는다).
    let zero_size_paragraph = explicit_zero_size_paragraph(para, styles);
    // A floating object's anchor character owns its font height even when
    // an exclusion frame composes the row instead of scalar reflow.
    let floating_anchors = if frame.models_exclusions() {
        floating_anchor_char_font_sizes_with_storage(para, styles, storage)?
    } else {
        Vec::new()
    };
    let header_footer_anchors = header_footer_anchor_font_sizes(para, styles, storage)?;
    let fallback_font_size = if para.text.is_empty() {
        let size = para
            .char_shapes
            .first()
            .and_then(|char_shape| styles.char_styles.get(char_shape.char_shape_id as usize))
            .map(|style| style.font_size)
            .unwrap_or(12.0);
        // [#8582] 워드 호환 문서의 빈 문단은 끝 표지(영문 슬롯 글꼴)의 배율로 잰다.
        word_compat_line_font_size(para, styles, line_spacing_type, 0..0, true)
            .map_or(size, |scaled| size.max(scaled))
    } else if zero_size_paragraph {
        0.0
    } else {
        12.0
    };
    // This matches the scalar path's terminal-control behavior: controls not
    // admitted to `FlowInlineControl` because they sit after the last visible
    // character enlarge the first line box without inventing a second width
    // accounting path.
    let terminal_inline_metrics = inline_controls
        .is_empty()
        .then(|| inline_control_line_metrics_hwp(para))
        .flatten();
    let terminal_inline_spacing_height = terminal_inline_metrics.and_then(|_| {
        para.controls
            .iter()
            .filter_map(inline_control_spacing_height_hwp)
            .max()
    });
    // Fresh rows inherit only provenance. Page/column-first, empty, indent,
    // paragraph-head, and FIRST/LAST are properties of the newly projected
    // physical row and must not leak from the cached first row.
    let source_tag = para
        .line_segs
        .first()
        .map(|segment| segment.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY)
        .unwrap_or(LineSeg::TAG_IMPLEMENTATION_PROPERTY);
    let first_row = frame.row_count();
    let frame_checkpoint = frame.try_append_checkpoint(storage)?;
    let mut cursor = FillCursor::replay_from_boundary(&tokens, start_char, start_char == 0);
    // 확정된 상자에서 저장 줄 없이 자동 조판한 문단은 마지막 음절까지
    // 실제 글자 폭으로 담는다. 한컴 2024 인쇄의 본문과 표 칸에서 동일하다.
    // 폭을 소비하지 않는 표식은 본문과 같은 폭을 쓴다. 강제 줄바꿈 앞 줄의 마지막 음절도
    // 같다(공연법 규제영향분석서 13쪽 칸 `법 제28조⏎제3호`, 자간 -16%: 한/글 2020 인쇄는
    // `법` 뒤에서 나눈다). 필드 값·개체에는 종전의 끝 전진 계약을 적용한다.
    let unsegmented_plain_paragraph = para.line_segs.is_empty()
        && para.layout_field_values.is_empty()
        && para.controls.iter().all(control_is_width_neutral_marker);
    cursor.fit_terminal_ink = unsegmented_plain_paragraph
        || (start_char == 0
            && !frame.models_exclusions()
            && (purpose == FramePurpose::StoredMarkerTailReflow
                || saved_marker_tail_owns_terminal_ink(
                    para,
                    &ParagraphBox::content(frame.horizontal.clone()),
                    styles,
                )));
    // 확정된 물리 구간은 원본 격자 폭 자체가 경계다. 추정 여유를 더하면
    // 4 HU 격자로 내린 칸에도 26 HU 초과 글자가 들어가 격자 계약이 무효화된다.
    cursor.allow_metric_tolerance = false;

    let result = (|| {
        while !cursor.finished {
            let row_frame_checkpoint = frame.try_append_checkpoint(storage)?;
            let cursor_checkpoint = cursor.clone();
            let mut candidate_height = frame_metrics_for_line(
                fallback_font_size,
                fallback_font_size,
                line_spacing_type,
                line_spacing_value,
                dpi,
            )
            .line_height;
            const MAX_ROW_HEIGHT_TRIALS: usize = 8;
            let mut attempted_trials = storage.vec(MAX_ROW_HEIGHT_TRIALS)?;

            loop {
                frame.try_restore_append_checkpoint(&row_frame_checkpoint, storage)?;
                cursor = cursor_checkpoint.clone();
                let intervals =
                    storage.collect(frame.try_carve(candidate_height, storage)?.iter().cloned())?;
                // Asked before filling so a degenerate carve costs no
                // tokenization, but it is the same question
                // `commit_carved_row` asks — one rule, not two.
                if !frame.carved_row_is_usable() {
                    return Ok(None);
                }
                let trial = (
                    frame.top,
                    candidate_height,
                    storage.collect(intervals.iter().cloned())?,
                );
                if attempted_trials.contains(&trial)
                    || attempted_trials.len() == MAX_ROW_HEIGHT_TRIALS
                {
                    return Ok(None);
                }
                attempted_trials.push(trial);

                let mut segments = storage.vec(intervals.len())?;
                // 번호·글머리표도 첫 물리 줄의 글자다. 뒤 줄에는 참여하지 않는다.
                let mut word_row_range: Option<std::ops::Range<usize>> = None;
                let mut maximum_font_size = if start_char == 0 && frame.row_count() == first_row {
                    marker_font_size
                } else {
                    0.0
                };
                let mut inline_metrics = (frame.row_count() == first_row)
                    .then_some(terminal_inline_metrics)
                    .flatten();
                let mut inline_spacing_height = (frame.row_count() == first_row)
                    .then_some(terminal_inline_spacing_height)
                    .flatten();
                let mut row_terminated = false;
                // "한 줄로 입력" 문단은 글이 구간 폭을 넘어도 줄을 나누지 않는다.
                let line_wrap_squeeze = frame.line_wrap_squeeze
                    || styles
                        .para_styles
                        .get(para.para_shape_id as usize)
                        .is_some_and(|style| style.line_wrap_squeeze);
                let interval_width = |index: usize, interval: &std::ops::Range<i32>| {
                    if line_wrap_squeeze {
                        return UNBROKEN_LINE_WIDTH_PX;
                    }
                    let width = crate::renderer::hwpunit_to_px(
                        interval.end.saturating_sub(interval.start),
                        dpi,
                    );
                    if index == 0 {
                        (width - marker_hang_px).max(1.0)
                    } else {
                        width
                    }
                };
                // 마커는 첫 구간만 소유한다. 낱말 회피도 같은 실제 가용 폭을 비교한다.
                let widest_available_px = intervals
                    .iter()
                    .enumerate()
                    .map(|(index, interval)| interval_width(index, interval))
                    .fold(0.0, f64::max);
                for (interval_index, interval) in intervals.into_iter().enumerate() {
                    let available_width_px = interval_width(interval_index, &interval);
                    // 들여쓰기·내어쓰기는 물리 행의 첫 구간만 소유한다.
                    // 같은 행에서 개체 반대편 구간으로 이어져도 다시 차감하지 않는다.
                    let interval_indent_px = if interval_index == 0 { indent_px } else { 0.0 };
                    // 같은 물리 줄의 다른 구간에 온전한 낱말이 들어가면 그대로 보존한다.
                    // 넓은 구간을 채운 뒤 좁은 옆 구간 때문에 글자 단위로 쪼개지 않는다.
                    if cursor.fallback_char_idx.is_none() {
                        if let Some(BreakToken::Text {
                            base_width,
                            end_idx,
                            ..
                        }) = tokens.get(cursor.token_index)
                        {
                            let word = FitWidthHwp::trimmed(
                                to_hwp(*base_width),
                                &letter_spacing_px,
                                *end_idx,
                            );
                            let fits = |width| {
                                text_token_fits_in_line_with_tolerance_hwp(
                                    0, word, 0, width, None, 0,
                                )
                            };
                            let widest_available = to_hwp(widest_available_px);
                            if available_width_px < widest_available_px
                                && !fits(to_hwp(available_width_px))
                                && fits(widest_available)
                            {
                                let boundary =
                                    char_index_to_utf16_offset(para, cursor.line_start_idx);
                                segments.push(RowSegment::new(
                                    boundary..boundary,
                                    interval,
                                    source_tag | LineSeg::TAG_EMPTY_SEGMENT,
                                ));
                                continue;
                            }
                        }
                    }
                    let tab_grid_origin_px = crate::renderer::hwpunit_to_px(interval.start, dpi)
                        + if interval_index == 0 {
                            marker_hang_px
                        } else {
                            0.0
                        };
                    cursor.tab_grid_origin_px = Some(tab_grid_origin_px);
                    let terminal = terminal_tokens.as_ref().and_then(|terminal_tokens| {
                        let mut replay = FillCursor::replay_from_boundary(
                            terminal_tokens,
                            cursor.line_start_idx,
                            cursor.is_first_line,
                        );
                        replay.allow_metric_tolerance = false;
                        replay.fit_terminal_ink = cursor.fit_terminal_ink;
                        replay.tab_grid_origin_px = Some(tab_grid_origin_px);
                        let filled = fill_one_interval(
                            terminal_tokens,
                            &text_chars,
                            available_width_px,
                            interval_indent_px,
                            tab_fill,
                            korean_break_unit,
                            condense_min_space,
                            &letter_spacing_px,
                            &gaps,
                            &mut replay,
                            None,
                        )?;
                        (filled.termination == FillTermination::ParagraphEnd)
                            .then_some((filled, replay))
                    });
                    let selected_space_metric = if terminal.is_some() {
                        SpaceMetric::Stored
                    } else {
                        space_metric
                    };
                    let filled = if let Some((filled, replay)) = terminal {
                        cursor = replay;
                        filled
                    } else {
                        let Some(filled) = fill_one_interval(
                            &tokens,
                            &text_chars,
                            available_width_px,
                            interval_indent_px,
                            tab_fill,
                            korean_break_unit,
                            condense_min_space,
                            &letter_spacing_px,
                            &gaps,
                            &mut cursor,
                            kerning_break_session.as_mut(),
                        ) else {
                            return Ok(None);
                        };
                        filled
                    };
                    let line = &filled.line;
                    word_row_range = Some(match word_row_range.take() {
                        Some(range) => range.start.min(line.start_idx)..range.end.max(line.end_idx),
                        None => line.start_idx..line.end_idx,
                    });
                    if !zero_size_paragraph {
                        maximum_font_size = maximum_font_size.max(line.max_font_size);
                        if let Some(size) = word_compat_line_font_size(
                            para,
                            styles,
                            line_spacing_type,
                            line.start_idx..line.end_idx,
                            false,
                        ) {
                            maximum_font_size = maximum_font_size.max(size);
                        }
                    }
                    maximum_font_size = maximum_font_size.max(floating_anchor_font_size_px(
                        &floating_anchors,
                        line.start_idx..line.end_idx,
                        filled.termination == FillTermination::ParagraphEnd,
                        text_chars.len(),
                    ));
                    maximum_font_size = maximum_font_size.max(floating_anchor_font_size_px(
                        &header_footer_anchors,
                        line.start_idx..line.end_idx,
                        filled.termination == FillTermination::ParagraphEnd,
                        text_chars.len(),
                    ));
                    if filled.termination == FillTermination::ParagraphEnd {
                        maximum_font_size = maximum_font_size.max(paragraph_end_font_size);
                    }
                    // 강제 줄 나눔 글자도 문단 끝 표지처럼 제 줄의 글자 상자를 갖는다(#7685).
                    // 나눔만 남은 줄이 12px 기본값으로 접히면 한/글 정본보다 줄마다
                    // 4.8px 짧다(80168 표 칸 `⏎②…` 첫 줄: 한/글 19.2px 간격).
                    if filled.termination == FillTermination::ForcedBreak {
                        let break_font_size = line
                            .end_idx
                            .checked_sub(1)
                            .and_then(|idx| para.char_shape_id_at(idx))
                            .and_then(|id| styles.char_styles.get(id as usize))
                            .map_or(0.0, |style| style.font_size);
                        maximum_font_size = maximum_font_size.max(break_font_size);
                    }
                    for control in inline_controls.iter().filter(|control| {
                        inline_control_flow::owns_line(control, line, text_chars.len())
                    }) {
                        inline_spacing_height =
                            inline_spacing_height.max(control.spacing_height_hwp);
                        let ascent_hwp = control.ascent_hwp();
                        inline_metrics = Some(inline_metrics.map_or(
                            (control.height_hwp, ascent_hwp),
                            |(height, ascent): (i32, i32)| {
                                (height.max(control.height_hwp), ascent.max(ascent_hwp))
                            },
                        ));
                    }
                    let text_start =
                        if start_char == 0 && frame.row_count() == first_row && segments.is_empty()
                        {
                            0
                        } else {
                            line_start_utf16_offset(para, line.start_idx, &inline_controls)
                        };
                    let text_end = line_start_utf16_offset(para, line.end_idx, &inline_controls)
                        .max(text_start);
                    let mut segment = RowSegment::new(text_start..text_end, interval, source_tag);
                    segment.space_metric = selected_space_metric;
                    segments.push(segment);

                    if filled.termination != FillTermination::IntervalFull {
                        row_terminated = true;
                        break;
                    }
                }

                // 문단 끝까지 채운 물리 줄에서만 종료 문자의 높이를 반영한다.
                // 같은 값으로 carve를 다시 수행해 측정과 실제 배치의 행 높이를 일치시킨다.
                if cursor.finished {
                    maximum_font_size =
                        maximum_font_size.max(paragraph_end_font_size_px(para, styles));
                    if let Some(size) =
                        word_compat_line_font_size(para, styles, line_spacing_type, 0..0, true)
                    {
                        maximum_font_size = maximum_font_size.max(size);
                    }
                }
                let mut metrics = frame_metrics_for_line(
                    maximum_font_size,
                    fallback_font_size,
                    line_spacing_type,
                    line_spacing_value,
                    dpi,
                );
                // [#8582] 워드 호환 문서의 줄 상자(기준선·고정 줄 간격). 개체 높이 반영 전이다.
                if let Some(frame) = word_compat_reframe(
                    styles,
                    line_spacing_type,
                    line_spacing_value,
                    dpi,
                    metrics.line_height,
                    metrics.text_height,
                    metrics.line_spacing,
                ) {
                    metrics.line_height = frame.line_height;
                    metrics.text_height = frame.text_height;
                    metrics.baseline_distance = frame.baseline_distance;
                    metrics.line_spacing = frame.line_spacing;
                }
                if let Some(height) = inline_spacing_height {
                    // Match scalar reflow: only participating objects enlarge
                    // the line-spacing basis, alongside this row's text strut.
                    metrics.line_spacing = compute_line_spacing_hwp(
                        line_spacing_type,
                        line_spacing_value,
                        metrics.line_height.max(height),
                        dpi,
                    );
                }
                if let Some((height_hwp, ascent_hwp)) = inline_metrics {
                    apply_inline_control_frame_height(&mut metrics, height_hwp, ascent_hwp);
                }
                // [#8582] 워드 호환 문서의 문단 마지막 줄 보정은 줄 상자 아래에 더한다.
                if cursor.finished {
                    let extra = word_compat_last_line_extra_px(
                        para,
                        styles,
                        line_spacing_type,
                        word_row_range.clone().unwrap_or(0..0),
                    );
                    if extra > 0.0 {
                        metrics.line_height += round_px_to_hwpunit(extra, dpi);
                        metrics.text_height = metrics.line_height;
                    }
                }
                // 줄 나눔이 끝난 단일 물리 줄에서만 문단 전체의 단일 서식을 쓴다.
                if cursor.finished && start_char == 0 && frame.row_count() == first_row {
                    if let Some(bordered) = unstored_bordered_char_frame(para, styles, dpi) {
                        if bordered.line_height == metrics.line_height {
                            metrics.text_height = bordered.text_height;
                            metrics.line_spacing = bordered.line_spacing;
                        }
                    }
                }
                let occupied_height = metrics.line_height.max(metrics.text_height);
                if occupied_height != candidate_height {
                    candidate_height = occupied_height;
                    continue;
                }

                if row_terminated && segments.len() < frame.current_intervals.len() {
                    let text_start = segments
                        .last()
                        .map(|segment| segment.text_range.end)
                        .unwrap_or(0);
                    for interval in frame.current_intervals[segments.len()..].iter().cloned() {
                        segments.push(RowSegment::new(
                            text_start..text_start,
                            interval,
                            source_tag | LineSeg::TAG_EMPTY_SEGMENT,
                        ));
                    }
                }

                // 반환용 LineSeg 사본만 표시하면 공통 프레임을 다시 읽는 소비자가
                // 들여쓰기를 잃는다. 확정하는 실제 행에도 같은 기록을 보존한다.
                // 부분 채움의 첫 행도 문단 첫 행은 아니다. 앞줄을 이미 수용했거나
                // 원문 중간에서 시작하면 같은 후속 줄의 내어쓰기를 게시한다.
                let indented = if start_char == 0 && frame.row_count() == first_row {
                    indentation_pattern.0
                } else {
                    indentation_pattern.1
                };
                let head = start_char == 0
                    && frame.row_count() == first_row
                    && paragraph_has_head(para_style);
                for (index, segment) in segments.iter_mut().enumerate() {
                    if indented && index == 0 {
                        segment.source_tag |= LineSeg::TAG_INDENTATION;
                    } else {
                        segment.source_tag &= !LineSeg::TAG_INDENTATION;
                    }
                    if head && index == 0 {
                        segment.source_tag |= LineSeg::TAG_PARAGRAPH_HEAD;
                    }
                }
                if frame
                    .try_commit_carved_row(metrics, segments, storage)?
                    .is_none()
                {
                    return Ok(None);
                }
                break;
            }
        }
        // [#7160] 저장 줄이 없는 TAC 표 host 에서만 말미 공백 줄을 앞 줄이 흡수한다 —
        // 표가 자기 줄을 얻으면서 그 앞에 남던 공백 줄이 한/글에는 없다.
        if fills_inline_tables {
            frame.try_absorb_whitespace_only_rows(&para.text, first_row, storage)?;
        }
        // 실제 행에 확정한 플래그를 그대로 투영한다. 평탄화한 segment 번호로
        // 첫/후속 줄을 다시 추측하면 같은 물리 행의 뒤 구간에 내어쓰기가 붙는다.
        Ok(Some(frame.try_project_line_segs_since(first_row, storage)?))
    })();

    let kerning_failed = kerning_break_session
        .as_ref()
        .and_then(|session| session.failed_reason())
        .is_some();
    if !matches!(result, Ok(Some(_))) {
        frame.restore_owned_append_checkpoint(frame_checkpoint);
    }
    drop(kerning_break_session);
    drop(kerning_transaction);
    if kerning_failed && result.is_ok() {
        // 한 boundary라도 예산/범위 검증에 실패하면 일부 K1 row를 게시하지
        // 않고 문단 전체를 원래 scalar transaction으로 다시 실행한다.
        return try_layout_paragraph_in_frame_impl(
            para,
            frame,
            styles,
            dpi,
            false,
            FrameStart::Scalar(start_char),
            purpose,
            storage,
        );
    }
    result
}

/// The metrics for one stored physical row, computed — never read off the
/// record.
///
/// §1.4.1 recomputes `vertical_pos`, `line_height`, `text_height`,
/// `baseline_distance` and `line_spacing` on both arms and writes them back
/// over the stored values, so the frame must never take them from the file.
/// The row's span is its own `text_start` to the next row's, and its size is
/// the largest char shape active over that span.
///
/// `line_spacing` agrees with HWP's stored value on 98.53% of rows
/// (1,133,166 measured); the residual is §2.14's metricCtx settlement — three
/// independent ceilings — and is characterised, not modelled.
pub(crate) fn stored_row_metrics(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
    row: &[LineSeg],
) -> Option<FrameRowMetrics> {
    let para_style = styles.para_styles.get(para.para_shape_id as usize);
    let line_spacing_type = para_style
        .map(|style| style.line_spacing_type)
        .unwrap_or(LineSpacingType::Percent);
    let line_spacing_value = para_style.map(|style| style.line_spacing).unwrap_or(160.0);
    let fallback_font_size = para
        .char_shapes
        .first()
        .and_then(|shape| styles.char_styles.get(shape.char_shape_id as usize))
        .map(|style| style.font_size)
        .unwrap_or(12.0);

    let span_start = row.first()?.text_start;
    let row_end = row.last()?.text_start;
    let span_end = para
        .line_segs
        .iter()
        .map(|segment| segment.text_start)
        .filter(|start| *start > row_end)
        .min()
        .unwrap_or(u32::MAX);
    let active = para
        .char_shapes
        .iter()
        .filter(|shape| shape.start_pos <= span_start)
        .map(|shape| shape.start_pos)
        .max();
    let max_font_size = para
        .char_shapes
        .iter()
        .filter(|shape| {
            (shape.start_pos >= span_start && shape.start_pos < span_end)
                || Some(shape.start_pos) == active
        })
        .filter_map(|shape| styles.char_styles.get(shape.char_shape_id as usize))
        .map(|style| style.font_size)
        .fold(0.0f64, f64::max);

    Some(frame_metrics_for_line(
        list_marker_metrics::include_marker(para, styles, span_start == 0, max_font_size),
        fallback_font_size,
        line_spacing_type,
        line_spacing_value,
        dpi,
    ))
}

/// 부분 재조판 앞줄도 현재 인라인 개체가 점유하는 높이와 기준선을 함께 소비한다.
/// 저장 좌표를 복사하지 않고 새 줄 채움과 같은 개체·줄 간격 참여 규칙을 적용한다.
fn stored_inline_row_metrics(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
    row: &[LineSeg],
    controls: &[FlowInlineControl],
) -> Option<FrameRowMetrics> {
    let mut metrics = stored_row_metrics(para, styles, dpi, row)?;
    let start = row.first()?.text_start;
    let last = row.last()?.text_start;
    let end = para
        .line_segs
        .iter()
        .map(|segment| segment.text_start)
        .filter(|offset| *offset > last)
        .min()
        .unwrap_or(u32::MAX);
    let mut inline_height = 0;
    let mut inline_ascent = 0;
    let mut spacing_height = 0;
    for control in controls
        .iter()
        .filter(|control| control.utf16_position >= start && control.utf16_position < end)
    {
        spacing_height = spacing_height.max(control.spacing_height_hwp.unwrap_or(0));
        inline_height = inline_height.max(control.height_hwp);
        inline_ascent = inline_ascent.max(control.ascent_hwp());
    }
    if spacing_height > 0 {
        let style = styles.para_styles.get(para.para_shape_id as usize);
        metrics.line_spacing = compute_line_spacing_hwp(
            style.map_or(LineSpacingType::Percent, |style| style.line_spacing_type),
            style.map_or(160.0, |style| style.line_spacing),
            metrics.line_height.max(spacing_height),
            dpi,
        );
    }
    apply_inline_control_frame_height(&mut metrics, inline_height, inline_ascent);
    Some(metrics)
}

/// Resolve a paragraph's stored rows through the caller's frame.
///
/// The stored records are a cache, not frame inputs. The frame always computes
/// the physical-row key `(count, column_start, segment_width)` first and admits
/// the cache only on exact equality. Staleness is an additional invalidator: a
/// geometrically matching record that describes obsolete text is still rebuilt.
pub(crate) fn resolve_stored_line_segs_in_frame(
    para: &Paragraph,
    frame: &mut LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    legacy_hwp3_stored_geometry: bool,
    miss_policy: StoredRowMissPolicy,
    stale: bool,
    // [#6175] 같은 세로 band의 용지/쪽 기준 어울림 개체 증거(HWPUNIT).
    // 저장 행의 결손 폭과 세로 위치가 함께 맞으면 좁음의 출처가 외부 기하다.
    float_carve_evidence: &[crate::renderer::float_placement::FloatCarveEvidence],
    known_square_band: bool,
) -> Option<StoredRowResolution> {
    match resolve_stored_line_segs_in_frame_with_storage(
        para,
        frame,
        styles,
        dpi,
        legacy_hwp3_stored_geometry,
        miss_policy,
        stale,
        float_carve_evidence,
        known_square_band,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn resolve_stored_line_segs_in_frame_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    frame: &mut LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    legacy_hwp3_stored_geometry: bool,
    miss_policy: StoredRowMissPolicy,
    stale: bool,
    // [#6175] 같은 세로 band의 용지/쪽 기준 어울림 개체 증거(HWPUNIT).
    // 저장 행의 결손 폭과 세로 위치가 함께 맞으면 좁음의 출처가 외부 기하다.
    float_carve_evidence: &[crate::renderer::float_placement::FloatCarveEvidence],
    known_square_band: bool,
    storage: &S,
) -> Result<Option<StoredRowResolution>, S::Error> {
    let rollback = if S::UNBOUNDED {
        None
    } else {
        Some(frame.try_append_checkpoint(storage)?)
    };
    let resolved = (|| -> Result<Option<StoredRowResolution>, S::Error> {
        Ok({
            // [#6102] 폭-중립 float 표 host 는 본문 프레임 게이트가 이미 통과시킨
            // 문단이다 — picture-band 게이트만으로 사양하면 저장 textpos 의
            // admission 검증이 통째로 빠져 결재문서본문 계열의 첫 줄이 우단 밖으로
            // 넘친다(36360328 +75px, 한글 2020 은 재래핑). 단, 이 계보는 **stale
            // (물리 위반) 증거가 있을 때만** 개입한다 — 증거 없이 admission 불일치
            // 만으로 재래핑하면 종전 무소유였던 float-host 문단의 확정 핀이 흔들린다.
            // 저장 줄이 아예 없으면 보호할 저장 기하가 없다. 폭-중립 표 호스트도
            // 아래 NO_LS fill로 보내 현재 frame의 줄 경계를 계산한다 (#6950).
            // [#7160] 글자처럼 취급 표 host 도 같은 축이다 — 저장 줄이 없으면 아래 NO_LS fill 이
            // 유일한 소유자이고, `inline_control_size_hwp` 가 그 표의 폭을 인라인 토큰으로 계상한다.
            // 거절하면 45자 합성 줄이 그대로 남아 표가 자기 줄을 못 얻는다(distribution_doc 3쪽).
            let tac_table_host_fill = para.line_segs.is_empty()
                && (supports_tac_table_band_frame_controls(para)
                    || supports_overlay_table_frame_controls(para)
                    || supports_overlay_shape_frame_controls(para));
            if !supports_picture_band_frame_controls(para)
                && !tac_table_host_fill
                && !no_ls_inline_object_host_fill(para)
                && !(para.line_segs.is_empty() && supports_inline_form_frame_controls(para))
            {
                if !supports_cached_body_frame_controls(para)
                    || (!stale && !para.line_segs.is_empty())
                {
                    return Ok(None);
                }
            }

            // NO_LS: there is no stored record to compare, so this is the rebuild case
            // outright and belongs to the frame's fill. The fill tokenizes through
            // `para.char_shapes`, which is the char-shape re-splitting #2632 needed —
            // a mixed-char-shape paragraph must measure the way it renders.
            if para.line_segs.is_empty() {
                return Ok(layout_paragraph_in_frame_with_storage(
                    para, frame, styles, dpi, storage,
                )?
                .map(|_| StoredRowResolution::Reflowed));
            }

            // HWP3-lineage stored rows use a legacy horizontal-origin lane that the
            // common ParaShape does not carry. The first sample16 mismatch is a
            // non-stale row stored at 2500..50024 while the common style resolves a
            // 5000..50024 Frame (margin 5000, hanging indent -2500). HWP3→HWP5 keeps
            // that stored origin too (#1892 round-trip: stored 0..42520 versus Frame
            // 1200..42520), so provenance — not the current container — owns the gate.
            // This is not a cache-key mismatch the common Frame can repair; it lacks
            // jurisdiction. Edited/stale text still takes the fresh fill below, and
            // NO_LS already took the Frame-owned branch above.
            if legacy_hwp3_stored_geometry && !stale {
                return Ok(None);
            }

            // 한 프레임은 다른 단·쪽의 시작을 소유하지 않는다. 저장 분할이 유효한
            // 문단의 전체 사다리를 이 프레임의 캐시와 비교해 거절한 뒤 다시 채우면,
            // 원래 단 경계와 후속 문단의 원점까지 사라진다. 편집·명시적 stale 경로는
            // 현재 프레임의 재조판 계약을 유지한다.
            if !stale
                && !para.stored_text_partition_is_dirty()
                && super::stored_row_fragments::crosses_physical_frame(para)
            {
                return Ok(None);
            }

            // #4755 §1 recomputes a FIRST..LAST split row as one physical row, and the
            // picture-band frame does exactly that because it holds the exclusion that
            // split it. A frame with no exclusions cannot: it carves one full-width
            // interval, so reflowing a split row there flattens it and destroys the
            // stored fragment geometry (#4690 `30098` p3 pi=48 stores `0..3402` and
            // `45305..48188` around a float; a full-width recompute loses the right
            // fragment entirely).
            //
            // An exclusion need not split one physical row into multiple slots. It can
            // leave one narrowed slot for several rows and then end, returning later
            // rows to the full frame width. #4090 pi=45 is exactly that shape: six
            // `0+26319` rows beside a Square table, followed by one `0+48188` row below
            // it. Different single-slot row extents therefore prove the same missing
            // per-band geometry as FIRST..LAST splitting. That is a limit of
            // jurisdiction, not a comparison tolerance — the frame declines rather
            // than claiming rows whose geometry it cannot compute, and the paragraph
            // stays with its established owner.
            //
            // This guard is live and load-bearing: it keeps cache admission and strict
            // reflow from flattening a split row when this frame lacks the exclusion
            // geometry that originally produced it. The multi-slot comparison becomes
            // live when a caller supplies those exclusions.
            if !frame.models_exclusions()
                && stored_rows_require_external_geometry(
                    para,
                    frame,
                    float_carve_evidence,
                    known_square_band,
                )
            {
                return Ok(None);
            }

            // 수식 대체 폭이 달라진 곳부터만 채운다. 앞행은 같은 프레임의 수용 검사와
            // 저장 줄 출처를 통과해야 하며, 실패하면 이 부분 경로는 결과를 남기지 않는다.
            if let Some(start_row) = remeasured_equation_start_row(para) {
                let checkpoint = frame.try_append_checkpoint(storage)?;
                let prefix_controls = flow_inline_controls_with_storage(para, styles, storage)?;
                if !para.stored_text_partition_is_dirty()
                    && !stored_rows_require_external_geometry(
                        para,
                        frame,
                        float_carve_evidence,
                        known_square_band,
                    )
                    && (start_row == 0
                        || frame.try_admit_stored_rows_with_storage(
                            &para.line_segs[..start_row],
                            |row| {
                                stored_inline_row_metrics(para, styles, dpi, row, &prefix_controls)
                            },
                            storage,
                        )?)
                {
                    if try_layout_paragraph_in_frame_impl(
                        para,
                        frame,
                        styles,
                        dpi,
                        true,
                        FrameStart::SourceUtf16(para.line_seg_text_start(start_row)),
                        FramePurpose::Body,
                        storage,
                    )?
                    .is_some()
                    {
                        return Ok(Some(StoredRowResolution::Reflowed));
                    }
                }
                frame.restore_owned_append_checkpoint(checkpoint);
                return Ok(None);
            }

            let entry_checkpoint = frame.try_append_checkpoint(storage)?;
            let cache_geometry_matches = stored_rows_reproduce_frame_expectation_with_storage(
                para, frame, styles, dpi, storage,
            )?;
            if cache_geometry_matches && !stale {
                return Ok(Some(StoredRowResolution::Stored));
            }

            // Admission commits recomputed rows into the frame. A stale cache must not
            // leave those rows behind before the fresh fill starts. Rejection already
            // restores internally, so this is deliberately idempotent on that arm.
            frame.restore_owned_append_checkpoint(entry_checkpoint);
            if !cache_geometry_matches
                && !stale
                && miss_policy == StoredRowMissPolicy::UnmodelledUnlessStale
            {
                return Ok(None);
            }
            if !cache_geometry_matches {
                report_stored_row_key_mismatch_with_storage(para, frame, styles, dpi, storage)?;
            }

            try_fill_frame_after_discarding_stored_rows(para, frame, styles, dpi, storage)?
                .map(|_| StoredRowResolution::Reflowed)
        })
    })();
    if resolved.is_err() {
        if let Some(checkpoint) = rollback {
            frame.restore_owned_append_checkpoint(checkpoint);
        }
    }
    resolved
}

fn try_fill_frame_after_discarding_stored_rows<S: Storage>(
    para: &Paragraph,
    frame: &mut LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<Option<Vec<LineSeg>>, S::Error> {
    // 확정된 목록 상자의 마지막 자동 줄이라는 증거만 폭 판정에 전달한다.
    // 나머지 플래그는 거절한 저장 줄의 기록이므로 새 줄의 기하에 쓰지 않는다.
    let purpose = if !frame.models_exclusions()
        && saved_marker_tail_owns_terminal_ink(
            para,
            &ParagraphBox::content(frame.horizontal.clone()),
            styles,
        ) {
        FramePurpose::StoredMarkerTailReflow
    } else {
        FramePurpose::Body
    };
    let mut input = storage.clone_paragraph(para)?;
    input.line_segs.clear();
    try_layout_paragraph_in_frame_impl(
        &input,
        frame,
        styles,
        dpi,
        true,
        FrameStart::Scalar(0),
        purpose,
        storage,
    )
}

/// [#6175] 저장 행의 결손 폭이 어울림 개체의 흐름 폭과 같다고 볼 허용 오차(HWPUNIT).
///
/// 개체와 본문 사이의 간격(한컴이 넣는 여백)이 이 안에 든다 — 156655489 실측 284,
/// 156647303 실측 도 같은 자릿수다. 1200HU ≈ 16px 로, 글자 한 칸(약 1000HU)보다
/// 크지 않게 잡아 서로 다른 폭의 개체를 우연히 맞추지 않는다.
const FLOAT_CARVE_MATCH_TOLERANCE_HU: i32 = 1200;

/// A one-unit layout quantum is enough to distinguish a real narrowed lane
/// from a full-width row after integer projection. Keep this local to stored
/// row provenance rather than exposing layout-frame internals.
const UNIFORM_INSET_MIN_DELTA_HU: i32 = 4;

/// Whether the frame's own carve reproduces every stored row — §1.4.1's
/// `(count, horzpos, horzsize)` cache key, computed before reuse.
///
/// Takes the frame by `&mut` and leaves an admitted paragraph's rows committed
/// in it, because that is what makes the answer checkable — a caller that wants
/// the frame's version of an admitted paragraph can `project_line_segs()` it.
/// A rejection restores the entry checkpoint, so the frame is exactly as it was
/// handed in.
///
/// **One reachability limit, stated rather than implied.** The multi-slot
/// FIRST..LAST comparison inside `try_admit_stored_rows` has no production
/// caller and cannot acquire one until float exclusions are wired through:
/// `ParagraphBox::frame` builds every body frame with an empty exclusion list,
/// so `models_exclusions()` is false at the only production call site and the
/// guard above turns split rows away before the comparison sees them. The
/// picture-band frame does hold exclusions, but it clears `line_segs` and
/// reflows rather than comparing. Until a float set reaches a body frame, the
/// multi-slot path is exercised by unit tests only.
pub(crate) fn stored_rows_reproduce_frame_expectation(
    para: &Paragraph,
    frame: &mut LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> bool {
    match stored_rows_reproduce_frame_expectation_with_storage(
        para,
        frame,
        styles,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn stored_rows_reproduce_frame_expectation_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    frame: &mut LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<bool, S::Error> {
    Ok({
        frame.try_admit_stored_rows_with_storage(
            &para.line_segs,
            |row| stored_row_metrics(para, styles, dpi, row),
            storage,
        )?
    })
}

/// Report a cache-key mismatch already found by the production admission gate.
///
/// Off unless `RHWP_DIAG_STORED_ROW_KEY` is set, so the production path pays
/// one `var_os` and no allocation. Probes a clone: a report must not be able to
/// move the frame it is reporting on.
fn report_stored_row_key_mismatch(
    para: &Paragraph,
    frame: &LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    match report_stored_row_key_mismatch_with_storage(
        para,
        frame,
        styles,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn report_stored_row_key_mismatch_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    frame: &LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<(), S::Error> {
    let _: () = {
        if std::env::var_os("RHWP_DIAG_STORED_ROW_KEY").is_none() {
            return Ok(());
        }
        let mut probe = crate::storage::try_clone(frame, storage)?;
        if !stored_rows_reproduce_frame_expectation_with_storage(
            para, &mut probe, styles, dpi, storage,
        )? {
            eprintln!(
                "DIAG_STORED_ROW_KEY mismatch rows={} stored=[{}]",
                para.line_segs.len(),
                {
                    let mut entries = storage.vec(para.line_segs.len())?;
                    for segment in &para.line_segs {
                        entries.push(storage.display(&format_args!(
                            "{}+{}",
                            segment.column_start, segment.segment_width
                        ))?);
                    }
                    storage.join(&entries, " ")?
                },
            );
        }
    };
    Ok(())
}

/// This mirrors `float_placement::horizontal_range`'s `HorzRelTo::Para`
/// rule: the host's left paragraph margin shifts the object reference, but
/// the right text margin does not shrink it.
fn picture_band_paragraph_reference(
    column_horizontal: &Range<i32>,
    host_margin_left: i32,
) -> Option<Range<i32>> {
    let start = column_horizontal.start.saturating_add(host_margin_left);
    (start < column_horizontal.end).then_some(start..column_horizontal.end)
}

/// Lay out one proven non-TAC Picture/Square band without reading stored
/// `LineSeg` geometry. One `LayoutFrame` remains live from the Picture's
/// source anchor through the first full-width paragraph boundary.
///
/// This is intentionally a fail-closed transaction. It accepts one host
/// Picture, treats only TAC Equations as inline flow, and rejects any
/// paragraph boundary that would require another layout owner.
///
/// Takes the column width in **pixels**, because that is what makes the
/// paragraph box here the same object the body path builds. It used to take
/// HWPUNIT and derive its own horizontal range as
/// `column_width_hwp - px_to_hwpunit(margin_right)`, where `ParagraphBox::body`
/// computes `px_to_hwpunit(column_width_px - margin_right_px)` — one truncation
/// against two. Those disagree by one HWPUNIT often enough to matter, and the
/// geometry pitch turns a one-unit disagreement into **four** whenever it
/// straddles a multiple of the pitch, because flooring `x - 1` where `x ≡ 0`
/// gives `x - 4`. Both routes publish `line_segs` that are persisted, so the
/// same paragraph could be written to disk with two different
/// `segment_width`s depending on whether a float was in its band.
///
/// The *column* box stays a local range rather than becoming a `ParagraphBox`:
/// float placement needs the column's own edges, unindented by paragraph
/// margins ([`picture_band_paragraph_reference`],
/// `float_placement::resolve_picture_exclusion`), and that is not what
/// `ParagraphBox` models. Stretching the type to cover both would put the
/// two coordinate systems back into one object, which is the confusion it
/// exists to prevent.
pub(crate) fn layout_picture_band(
    paragraphs: &[Paragraph],
    host_index: usize,
    column_width_px: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
    // [#6202] 용지 기준(`Paper`/`Page`) 어울림 개체를 재는 데 필요한 본문 상자의 용지 원점.
    paper_origin_px: (f64, f64),
) -> Option<PictureBandLayout> {
    layout_picture_band_impl(
        paragraphs,
        host_index,
        column_width_px,
        styles,
        dpi,
        paper_origin_px,
        false,
    )
}

/// Container flows carry the actual exclusion geometry, so stored rows can be
/// admitted against that frame instead of being treated as full-width text.
pub(crate) fn layout_container_picture_band(
    paragraphs: &[Paragraph],
    host_index: usize,
    column_width_px: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
    admit_stored: bool,
) -> Option<PictureBandLayout> {
    layout_picture_band_impl(
        paragraphs,
        host_index,
        column_width_px,
        styles,
        dpi,
        (0.0, 0.0),
        admit_stored,
    )
}

fn layout_picture_band_impl(
    paragraphs: &[Paragraph],
    host_index: usize,
    column_width_px: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
    paper_origin_px: (f64, f64),
    admit_stored: bool,
) -> Option<PictureBandLayout> {
    let host = paragraphs.get(host_index)?;
    let column_horizontal = 0..px_to_hwpunit(column_width_px, dpi);
    let margins_for = |paragraph: &Paragraph| {
        let style = styles.para_styles.get(paragraph.para_shape_id as usize);
        (
            style.map(|value| value.margin_left).unwrap_or(0.0),
            style.map(|value| value.margin_right).unwrap_or(0.0),
        )
    };
    // `body_for_style`, like every other body route. An earlier revision used
    // bare `body` here on the argument that the list-origin blocker was a
    // separate decision — that was scope deferral, not a reason, and it left
    // this route publishing a different origin from the edit route for the same
    // list paragraph.
    let box_for = |paragraph: &Paragraph| {
        let paragraph_box = ParagraphBox::body_for_style(
            column_width_px,
            styles.para_styles.get(paragraph.para_shape_id as usize),
            dpi,
        );
        // Supersedes the old `(start < end)` test, and is strictly stronger:
        // that one ran before the geometry pitch, so a base of width 1..3 with
        // a misaligned left edge passed it and then inverted.
        paragraph_box.is_usable().then_some(paragraph_box)
    };
    let host_box = box_for(host)?;
    let host_horizontal = host_box.effective();
    let host_margin_left = px_to_hwpunit(margins_for(host).0, dpi);
    let host_paragraph_horizontal =
        picture_band_paragraph_reference(&column_horizontal, host_margin_left)?;

    // 그림은 한 장만 받는다. [#8399] 어울림 도형은 개수와 관계없이 각자 밴드를 더한다.
    let band_objects: Vec<(usize, &Control)> = host
        .controls
        .iter()
        .enumerate()
        .filter(|(_, control)| control_moves_body_rows(control))
        .collect();
    // 자리차지 개체는 줄 폭을 깎지 않으므로 그림이 여럿이어도 각자 밴드를 더한다.
    let topbottom_only = !band_objects.is_empty()
        && band_objects
            .iter()
            .all(|(_, control)| control_owns_topbottom_band(control));
    if band_objects.is_empty()
        || (!topbottom_only
            && band_objects
                .iter()
                .filter(|(_, control)| matches!(control, Control::Picture(_)))
                .count()
                > 1)
    {
        return None;
    }
    let spacing_for = |paragraph: &Paragraph| {
        styles
            .para_styles
            .get(paragraph.para_shape_id as usize)
            .map_or((0.0, 0.0), |style| {
                (style.spacing_before, style.spacing_after)
            })
    };
    // 첫 줄의 세로 위치는 문단 위 간격을 이미 지난 자리다. 자리차지 개체의 오프셋은 그 간격 앞,
    // 곧 문단 상단에서 잰다. 둘째 줄부터는 개체 표식이 든 줄의 위가 기준이다.
    let host_lead = if topbottom_only {
        px_to_hwpunit(spacing_for(host).0, dpi)
    } else {
        0
    };

    // Empty block anchors are owned by the existing object-flow path. The band owns rows only
    // when the host has text to place around the object.
    if host.text.trim().is_empty()
        && band_objects
            .iter()
            .any(|(_, control)| control_owns_topbottom_band(control))
    {
        return None;
    }

    // A paragraph-relative Picture starts at its control's raw UTF-16 stream
    // position, not necessarily at the first visible character. Lay out a
    // clean, full-width host first so the anchor row has no stored-LineSeg
    // dependency.
    let mut anchor_input = host.clone();
    anchor_input.line_segs.clear();
    let mut anchor_frame = host_box.frame(0);
    let anchor_rows = layout_paragraph_in_frame(&anchor_input, &mut anchor_frame, styles, dpi)?;
    let raw_positions = host.control_utf16_positions();
    let paper = crate::renderer::float_placement::PaperOrigin {
        body_left: px_to_hwpunit(paper_origin_px.0, dpi),
        body_top: px_to_hwpunit(paper_origin_px.1, dpi),
        // 밴드는 host 문단에서 시작한다 — 그 문단의 저장 절대 위치가 로컬 원점이다.
        band_abs_top: host
            .line_segs
            .iter()
            .find(|seg| seg.tag & 0x8000_0000 == 0)
            .map(|seg| seg.vertical_pos)
            .unwrap_or(0),
    };
    let mut exclusions: Vec<crate::renderer::layout_frame::FrameExclusion> =
        Vec::with_capacity(band_objects.len());
    let mut stack = crate::renderer::float_placement::ObjectStack::new(
        crate::renderer::float_placement::ObjectColumn {
            left: paper.body_left,
            width: column_horizontal.end,
        },
    );
    for (control_index, control) in band_objects {
        let raw_start = raw_positions.get(control_index).copied()?;
        let row = anchor_rows
            .iter()
            .rposition(|row| row.text_start <= raw_start)?;
        let anchor_top = if !topbottom_only {
            anchor_rows[row].vertical_pos
        } else if row == 0 {
            -host_lead
        } else {
            // 앞 개체가 밀어낸 뒤의 앞 줄 끝에서 잰다. 줄 폭은 그대로라 줄 나눔은 같다.
            let mut placed = host_box.frame_with(0, exclusions.clone());
            layout_paragraph_in_frame(&anchor_input, &mut placed, styles, dpi)?;
            let rows = placed.project_line_segs_since(0);
            let previous = rows.get(row - 1)?;
            previous
                .vertical_pos
                .saturating_add(previous.line_height)
                .saturating_add(previous.line_spacing)
        };
        let exclusion = match control {
            Control::Picture(picture) => {
                crate::renderer::float_placement::resolve_picture_exclusion(
                    picture,
                    column_horizontal.clone(),
                    host_paragraph_horizontal.clone(),
                    anchor_top,
                    paper,
                )
            }
            Control::Shape(shape) => crate::renderer::float_placement::resolve_shape_exclusion(
                shape,
                column_horizontal.clone(),
                host_paragraph_horizontal.clone(),
                anchor_top,
                paper,
            ),
            Control::Equation(equation) => {
                crate::renderer::float_placement::resolve_equation_exclusion(
                    equation,
                    column_horizontal.clone(),
                    anchor_top,
                )
            }
            _ => None,
        }?;
        exclusions.push(if topbottom_only {
            stack.place(control, exclusion)
        } else {
            exclusion
        });
    }
    let exclusion_end = exclusions
        .iter()
        .map(|exclusion| exclusion.vertical.end)
        .max()?;
    let mut frame = host_box.frame_with(0, exclusions);
    let mut line_segs = Vec::new();
    let mut space_metrics = Vec::new();
    let mut preserved_stored = Vec::new();

    for (paragraph_index, paragraph) in paragraphs.iter().enumerate().skip(host_index) {
        if frame.top >= exclusion_end {
            break;
        }

        let paragraph_style = styles.para_styles.get(paragraph.para_shape_id as usize);
        // [#8399] host 앞의 나눔(구역 첫 문단의 구역 나눔 등)은 밴드가 시작하기 전의 경계다.
        // 밴드 안에서 새 단·쪽을 여는 것은 뒤 문단의 나눔뿐이다.
        let successor = paragraph_index != host_index;
        if (successor && paragraph.column_type != ColumnBreakType::None)
            || paragraph_style.is_some_and(|style| {
                (!topbottom_only
                    && (style.spacing_before.abs() > f64::EPSILON
                        || style.spacing_after.abs() > f64::EPSILON))
                    || (successor && style.page_break_before)
            })
            || box_for(paragraph)?.effective() != host_horizontal
            || (successor && paragraph.controls.iter().any(control_moves_body_rows))
        {
            return None;
        }

        if successor && topbottom_only {
            let gap = spacing_for(&paragraphs[paragraph_index - 1]).1 + spacing_for(paragraph).0;
            frame.top = frame.top.saturating_add(px_to_hwpunit(gap, dpi));
        }
        let mut input = paragraph.clone();
        // A picture-band projection is freshly computed implementation state,
        // even when the source paragraph had authentic cached rows. Clearing
        // the cache prevents row-local flags from leaking and keeps vpos ladder
        // repair from treating the fresh zero-origin row as a saved reset.
        let first_row = frame.row_count();
        let preserved = if admit_stored && !crate::renderer::para_has_no_stored_line_segs(paragraph)
        {
            resolve_stored_line_segs_in_frame(
                paragraph,
                &mut frame,
                styles,
                dpi,
                false,
                StoredRowMissPolicy::Reflow,
                paragraph.stored_text_partition_is_dirty(),
                &[],
                true,
            )? == StoredRowResolution::Stored
        } else {
            input.line_segs.clear();
            layout_paragraph_in_frame(&input, &mut frame, styles, dpi)?;
            false
        };
        let paragraph_lines = if preserved {
            paragraph.line_segs.clone()
        } else {
            frame.project_line_segs_since(first_row)
        };
        space_metrics.push(frame.project_space_metrics_since(first_row));
        line_segs.push(paragraph_lines);
        preserved_stored.push(preserved);
    }

    // 구역의 마지막 문단에서 끝난 밴드는 더 깎을 줄이 없다 — 남은 배제 높이는 흐름에 영향이
    // 없다(#8399: 한/글도 마지막 문단만 깎고 끝낸다). 다만 글이 있는 줄을 하나도 깎지 않았으면 밴드가
    // 흐름을 바꾸지 않는다 — 그 문단들의 줄은 평범한 소유자(빈 그림 문단은 #1151)가 낸다.
    // 자리차지 개체는 겹치는 줄만 내리므로, 개체에 닿기 전에 구역이 끝나도 줄 자리는 이미 정해졌다.
    let band_closed = frame.top >= exclusion_end
        || (topbottom_only && host_index + line_segs.len() == paragraphs.len())
        || (host_index + line_segs.len() == paragraphs.len()
            && paragraphs[host_index..]
                .iter()
                .zip(&line_segs)
                .any(|(paragraph, rows)| {
                    paragraph.text.chars().any(|ch| !ch.is_whitespace())
                        && rows.iter().any(|row| {
                            row_is_carved_from_box(
                                row.column_start,
                                row.segment_width,
                                &host_horizontal,
                            )
                        })
                }));
    (!line_segs.is_empty() && band_closed).then_some(PictureBandLayout {
        paragraph_range: host_index..host_index + line_segs.len(),
        line_segs,
        space_metrics,
        preserved_stored,
    })
}

/// 문단의 line_segs를 텍스트 내용과 **문단 상자**에 맞게 재계산한다.
///
/// 텍스트 편집(삽입/삭제) 후 호출하여 줄 바꿈을 재배치한다.
///
/// 인자는 폭이 아니라 [`ParagraphBox`] 다 — 호출자가 자기 좌표계를 말해야 한다.
/// 폭만 받던 종전 계약은 원점을 잃었고, 그 결과 본문 편집이 `column_start=0`,
/// `segment_width=가용폭` 을 발행해 HWP 의 저장 기록(열 기준 `column_start=여백`)
/// 과도, 렌더 프레임이 깎는 상자와도 어긋났다.
pub(crate) fn reflow_line_segs(
    para: &mut Paragraph,
    paragraph_box: ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    let _ = reflow_line_segs_impl(para, paragraph_box, styles, dpi, None, false, true);
    super::equation_line_metrics::publish_regenerated_rows(para, styles);
}

/// 앞 `kept`줄은 그대로 두고, `start`(UTF-16) 글자부터 뒤를 `paragraph_box` 너비로 다시 접는다.
///
/// `start`는 저장 줄의 시작이 아니어도 된다. 너비가 다른 단을 거쳐 다시 나눈 각주 조각을
/// 또 다른 너비의 단으로 이을 때, 앞 단에서 다시 나눈 줄의 시작부터 접는다
/// (`footnote_frames::refold_note_paragraphs`). 그때 `kept`째 저장 줄은 `start` 앞에서 끝난다.
pub(crate) fn reflow_line_segs_from(
    para: &mut Paragraph,
    kept: usize,
    start: u32,
    paragraph_box: ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> bool {
    if kept == 0 || kept > para.line_segs.len() || !paragraph_box.is_usable() {
        return false;
    }
    let vertical_pos = para.line_segs.get(kept).map_or_else(
        || {
            let last = &para.line_segs[kept - 1];
            last.vertical_pos + last.line_height + last.line_spacing
        },
        |line| line.vertical_pos,
    );
    let mut frame = paragraph_box.frame(vertical_pos);
    let tail = match try_layout_paragraph_in_frame_impl(
        para,
        &mut frame,
        styles,
        dpi,
        true,
        FrameStart::SourceUtf16(start),
        FramePurpose::Body,
        &Unbounded,
    ) {
        Ok(Some(tail)) if !tail.is_empty() => tail,
        Ok(_) => return false,
        Err(never) => match never {},
    };
    let tail_metrics = match frame.try_project_space_metrics_since(0, &Unbounded) {
        Ok(metrics) => metrics,
        Err(never) => match never {},
    };
    let mut lines = para.line_segs[..kept].to_vec();
    lines.extend(tail);
    let mut metrics: Vec<_> = para
        .layout_space_metrics
        .iter()
        .filter(|(position, _)| *position < start)
        .cloned()
        .collect();
    metrics.extend(tail_metrics);
    para.replace_line_segs_with_space_metrics(lines, metrics);
    super::equation_line_metrics::publish_regenerated_rows(para, styles);
    true
}

/// 셀 분할로 저장 폭이 stale해진 문단을 다시 조판한다.
///
/// 한컴은 좁아진 셀에서만 본문 뒤의 inline control을 별도 source line으로 저장한다.
/// 이 규칙을 일반 reflow에 적용하면 원본 문서의 이미 권위적인 control host line까지
/// 분리되어 pagination이 달라진다 (#4138/#2424). 호출자는 split 직후 stale-cell
/// 복구 경로로 한정한다.
pub(crate) fn reflow_line_segs_after_cell_split(
    para: &mut Paragraph,
    paragraph_box: ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    let _ = reflow_line_segs_impl(para, paragraph_box, styles, dpi, None, true, true);
    super::equation_line_metrics::publish_regenerated_rows(para, styles);
}

/// 저장 LINE_SEG가 유효한 셀 텍스트 편집은 수정된 줄 이전의 경계를 그대로 둔다.
///
/// 한컴은 중간 줄의 짧은 edit에서 문단 전체를 다시 나누지 않는다. prefix 경계를 다시
/// 계산하면 뒤 줄의 가용 폭이 인위적으로 커져 실제 HWP 저장본과 다른 다음 줄 전환을 만들 수
/// 있다. 단, prefix가 유효한 token 경계일 때만 보존하며, 합성 문단·첫 줄 edit·inline control은
/// 기존 full reflow로 안전하게 폴백한다.
pub(crate) fn reflow_line_segs_after_cell_text_edit(
    para: &mut Paragraph,
    paragraph_box: ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
    edit_char_offset: usize,
) -> bool {
    let preserved = reflow_line_segs_impl(
        para,
        paragraph_box,
        styles,
        dpi,
        Some(edit_char_offset),
        false,
        true,
    );
    super::equation_line_metrics::publish_regenerated_rows(para, styles);
    preserved
}

/// 저장 `LINE_SEG` 사다리가 배치 권위를 갖는 구역의 합성 문단을 재조판한다.
///
/// 익명화·부분 편집으로 저장 줄이 빠졌어도 새 개체 줄의 간격 기준은
/// 호스트 글자모양이다. 저장 좌표와의 혼합은 소비 경로에서 구분하며,
/// 쪽수 핀을 맞추기 위해 글자 크기를 고정 기본값으로 낮추지 않는다.
/// 전면 합성 문서는 `reflow_line_segs` 를 쓴다.
pub(crate) fn reflow_line_segs_in_stored_section(
    para: &mut Paragraph,
    paragraph_box: ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    let _ = reflow_line_segs_impl(para, paragraph_box, styles, dpi, None, false, true);
    super::equation_line_metrics::publish_regenerated_rows(para, styles);
}

fn reflow_line_segs_impl(
    para: &mut Paragraph,
    paragraph_box: ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
    preserve_prefix_for_edit: Option<usize>,
    split_stale_cell_reflow: bool,
    object_line_font_basis: bool,
) -> bool {
    // 한 줄 셀을 편집하면 기존 줄의 소유권도 끝난다. 재생성된 줄은
    // 저장 후에도 원본 한컴 줄에만 적용하는 자간 판정으로 돌아가지 않는다.
    let edited_squeeze = paragraph_box.is_usable()
        && paragraph_box.line_wrap_squeeze()
        && (preserve_prefix_for_edit.is_some() || para.stored_text_partition_is_dirty());
    let preserved = match try_reflow_line_segs_impl(
        para,
        paragraph_box,
        styles,
        dpi,
        if edited_squeeze {
            None
        } else {
            preserve_prefix_for_edit
        },
        split_stale_cell_reflow,
        object_line_font_basis,
        &Unbounded,
    ) {
        Ok(result) => result,
        Err(never) => match never {},
    };
    if edited_squeeze {
        for line in &mut para.line_segs {
            line.tag |= LineSeg::TAG_IMPLEMENTATION_PROPERTY;
        }
    }
    preserved
}

pub(crate) fn try_reflow_line_segs<S: Storage>(
    para: &mut Paragraph,
    paragraph_box: ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<(), S::Error> {
    try_reflow_line_segs_impl(para, paragraph_box, styles, dpi, None, false, true, storage)?;
    super::equation_line_metrics::publish_regenerated_rows(para, styles);
    Ok(())
}

fn try_reflow_line_segs_impl<S: Storage>(
    para: &mut Paragraph,
    paragraph_box: ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
    preserve_prefix_for_edit: Option<usize>,
    split_stale_cell_reflow: bool,
    object_line_font_basis: bool,
    storage: &S,
) -> Result<bool, S::Error> {
    // An impossible box publishes nothing, and this must be the first thing
    // that happens — before the memo invalidation below, which is already a
    // mutation.
    //
    // The render path has refused since it had a box to refuse
    // (`recompose_stored_lines_in_frame`); the edit path never did, so a
    // paragraph whose margins exceed its column reached `make_line_seg` with a
    // negative `seg_width_hwp` and published `segment_width < 0` on every row.
    // That is not a rendering artifact: `segment_width` goes to disk through
    // `serializer::body_text`'s `write_i32` and raw into the HWPX
    // `linesegarray`, so the corrupt extent is written to the file. Both paths
    // now ask `ParagraphBox::is_usable()`, which is where the reasoning for
    // refusing rather than flooring lives.
    //
    // `false` is the right return: it is the "prefix was not preserved" value,
    // so the one consumer that reads it (`reflow_cell_paragraph`) takes its
    // conservative branch.
    if !paragraph_box.is_usable() {
        return Ok(false);
    }
    // 입력 편집으로 무효화한 줄만 이전 RIGHT 전진을 버린다. Undo가 원래
    // 문단 메타를 복원한 뒤 줄을 구성하는 경우까지 캐시를 지우면 안 된다.
    // 실제 탭에 대응하는 폭의 두 워드만 비우며 정렬·채움·순번과 남는
    // 원본 메타는 보존한다. 새 전진은 현재 문단 TabDef로 계산한다.
    if para.stored_text_partition_is_dirty() {
        let tab_count = para.text.chars().filter(|&ch| ch == '\t').count();
        for extension in para.tab_extended.iter_mut().take(tab_count) {
            if extension[2] >> 8 == 2 {
                extension[0] = 0;
                extension[1] = 0;
            }
        }
    }
    // [#4677] 줄을 다시 계산하면 이전에 붙여 둔 조판 전용 보강 줄은 사라진다 — 표식을
    // 남겨 두면 실제 줄을 저장에서 잘라 내게 된다.
    para.layout_only_fill_lines = 0;
    let orig = para.line_segs.first().cloned();
    // 상자 하나가 발행 기록과 프레임 둘 다의 출처다 — 종전엔 `segment_width` 를
    // 폭에서, 프레임 상자를 또 폭에서 따로 만들어 둘이 어긋날 수 있었다.
    let published_horizontal = paragraph_box.effective();
    let seg_width_hwp = paragraph_box.width_hwp();
    // [#7418·#7436] 판정 폭에서만 목록 마커 폭을 뺀다 — 프레임 채움
    // (`layout_paragraph_in_frame`)과 같은 계약이다. 게시 폭(`seg_width_hwp`)은 마커 자리를 포함한다.
    let para_style = styles.para_styles.get(para.para_shape_id as usize);
    let indent_px = if reflow_indentation_pattern(para_style, &para.line_segs, seg_width_hwp)
        == (false, false)
    {
        0.0
    } else {
        para_style.map_or(0.0, |style| style.indent)
    };
    let (marker_hang_px, indent_px) = list_marker_breaker_box(para, styles, indent_px);
    let available_width_px = (paragraph_box.width_px(dpi) - marker_hang_px).max(1.0);
    // "한 줄로 입력" 문단은 글이 폭을 넘어도 줄을 나누지 않는다.
    let line_wrap_squeeze = paragraph_box.line_wrap_squeeze()
        || para_style.is_some_and(|style| style.line_wrap_squeeze);
    let available_width_px = if line_wrap_squeeze {
        UNBROKEN_LINE_WIDTH_PX
    } else {
        available_width_px
    };

    let has_valid_orig = para
        .line_segs
        .iter()
        .all(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0);
    let inline_shape_host =
        super::inline_frame_admission::supports_inline_shape_frame_controls(para);
    if !split_stale_cell_reflow
        && (supports_inline_picture_frame_controls(para)
            || inline_shape_host
            || supports_inline_form_frame_controls(para))
    {
        // An edit invalidates the old text/control partition together. Project
        // invisible control slots before filling, rather than measuring text
        // alone and attaching an end-of-paragraph picture during paint. The
        // returned raw UTF-16 rows are consumed by measurement, paint and save.
        let mut input = storage.clone_record(para)?;
        input.line_segs.clear();
        let mut frame = paragraph_box.frame(orig.as_ref().map_or(0, |line| line.vertical_pos));
        if let Some(mut lines) = try_layout_paragraph_in_frame_impl(
            &input,
            &mut frame,
            styles,
            dpi,
            true,
            FrameStart::Scalar(0),
            FramePurpose::Body,
            storage,
        )? {
            // #10790. 새 줄의 위치는 프레임이 결정하되, 기존 저장 줄의 출처는 유지한다.
            // 임시 입력의 줄을 비웠다는 이유로 HWPX에서 실제 편집 결과를 누락하지 않는다.
            if inline_shape_host && orig.is_some() && has_valid_orig {
                for line in &mut lines {
                    line.tag &= !LineSeg::TAG_IMPLEMENTATION_PROPERTY;
                }
            }
            para.replace_line_segs_with_space_metrics(
                lines,
                frame.try_project_space_metrics_since(0, storage)?,
            );
            return Ok(false);
        }
    }

    // ParaPr의 줄간격 설정 (합성 LineSeg에서 line_spacing 계산에 사용)
    let para_style = styles.para_styles.get(para.para_shape_id as usize);
    let ls_type = para_style
        .map(|s| s.line_spacing_type)
        .unwrap_or(LineSpacingType::Percent);
    let ls_value = para_style.map(|s| s.line_spacing).unwrap_or(160.0);

    // 줄별 max_font_size에 따라 line_height/text_height/baseline_distance를 계산
    // 한컴은 줄마다 최대 폰트 크기에 맞게 다른 치수를 사용
    let zero_size_paragraph = explicit_zero_size_paragraph(para, styles);
    let make_line_seg = |utf16_start: u32, max_font_size: f64| -> LineSeg {
        let max_font_size =
            list_marker_metrics::include_marker(para, styles, utf16_start == 0, max_font_size);
        let fs = if max_font_size > 0.0 {
            max_font_size
        } else if zero_size_paragraph {
            0.0
        } else {
            12.0
        };
        let line_height_hwp = font_size_to_line_height(fs, dpi);
        let text_height_hwp = line_height_hwp;
        let baseline_distance_hwp = baseline_distance_hwp(line_height_hwp);
        let line_spacing_hwp = compute_line_spacing_hwp(ls_type, ls_value, line_height_hwp, dpi);
        // [#8582] 워드 호환 문서의 줄 상자(기준선·고정 줄 간격).
        let (line_height_hwp, text_height_hwp, baseline_distance_hwp, line_spacing_hwp) =
            match word_compat_reframe(
                styles,
                ls_type,
                ls_value,
                dpi,
                line_height_hwp,
                text_height_hwp,
                line_spacing_hwp,
            ) {
                Some(frame) => (
                    frame.line_height,
                    frame.text_height,
                    frame.baseline_distance,
                    frame.line_spacing,
                ),
                None => (
                    line_height_hwp,
                    text_height_hwp,
                    baseline_distance_hwp,
                    line_spacing_hwp,
                ),
            };
        // [Task #1811] 원본 linesegarray 부재(orig=None) 시 합성 seg 에 구현속성
        // 태그를 부여 — vpos 보정 등에서 실제 저장 증거와 구분한다 (컨버터의
        // 합성 lineseg flags=0x8000_0000 관례와 정합).
        let orig_tag = orig
            .as_ref()
            .map(|ls| ls.tag)
            .unwrap_or(LineSeg::TAG_SINGLE_SEGMENT_LINE | LineSeg::TAG_IMPLEMENTATION_PROPERTY);
        LineSeg {
            text_start: utf16_start,
            line_height: line_height_hwp,
            text_height: text_height_hwp,
            baseline_distance: baseline_distance_hwp,
            line_spacing: line_spacing_hwp,
            column_start: published_horizontal.start,
            segment_width: seg_width_hwp,
            tag: if orig_tag != 0 {
                orig_tag
            } else {
                LineSeg::TAG_SINGLE_SEGMENT_LINE
            },
            ..Default::default()
        }
    };

    if para.text.is_empty() {
        // [#4677] 각 인라인 개체의 **UTF-16 오프셋**을 함께 들고 다닌다. lineseg 의
        // `text_start` 는 PARA_TEXT 안의 코드유닛 위치이고 확장 제어문자 하나가 8 유닛을
        // 차지하므로, 컨트롤 인덱스를 그대로 쓰면 둘째 줄이 첫 제어문자 블록 한가운데(=1)를
        // 가리킨다. 한글 2022 는 그런 문서를 열 때 본문을 통째로 버리고 빈 1쪽으로 연다
        // (10k 전수 스윕의 x2h 본문 소실군 — 저장본은 rhwp 재파싱만 통과하는 함정).
        // [#9058] 줄 시작은 제어 위치(`control_source_positions`)와 같은 축으로 센다. 제어 앞에
        // 놓인 `controls[]` 밖 슬롯(누름틀 끝·제목 차례 표시)을 빼면 그 뒤 개체가 저장 줄보다
        // 8유닛 앞에서 시작하고, 제어 위치와 비교할 때 한 줄 뒤로 판정된다.
        let mut seen_object = false;
        let inline_sizes = storage.collect(
            para.controls
                .iter()
                .enumerate()
                .scan(0u32, |utf16_pos, (index, ctrl)| {
                    let start = *utf16_pos
                        + para.trailing_auxiliary_slots_before(index) * CTRL_CHAR_CODE_UNITS;
                    if ctrl.occupies_ctrl_char_slot() {
                        *utf16_pos += CTRL_CHAR_CODE_UNITS;
                    }
                    Some((start, ctrl))
                })
                .filter_map(|(start, ctrl)| {
                    let occupied = inline_control_occupied_size_hwp(ctrl, styles, dpi);
                    // [#8684] 필드 시작 밖의 줄 내용 제어 문자는 첫 개체 앞에서만 센다.
                    // 개체 뒤 표식이 만드는 꼬리 줄은 이 이슈가 확인한 범위가 아니다.
                    let marker = matches!(ctrl, Control::Field(_))
                        || (!seen_object && control_is_line_content_marker(ctrl));
                    seen_object |= occupied.is_some();
                    occupied
                        .map(|occupied| (start, Some(occupied)))
                        .or_else(|| {
                            (marker || inline_frame_input::is_nonflow_anchor(ctrl))
                                .then_some((start, None))
                        })
                }),
        )?;
        if inline_sizes.iter().any(|(_, occupied)| occupied.is_some()) {
            // 개체만 있는 줄도 본문과 같은 들여쓰기/내어쓰기 폭을 소비한다.
            // 게시 segment_width는 유지하고 줄 나눔의 가용 폭에서만 뺀다.
            let max_line_width = |line_index: usize| {
                let indent = if line_index == 0 {
                    indent_px.max(0.0)
                } else {
                    (-indent_px).max(0.0)
                };
                px_to_hwpunit((available_width_px - indent).max(1.0), dpi)
            };
            let mut line_specs: Vec<(u32, i32, i32)> = Vec::new();
            let mut line_start = 0u32;
            let mut line_width = 0i32;
            let mut line_height = 0i32;
            // 필드 시작 등 줄 내용 제어 문자(#8684)와 종이층 개체의 앵커는 폭이 없어도 줄의 내용이다. 한/글 2020은 그 뒤
            // 글자처럼 취급 개체가 남은 폭에 들지 않으면 개체를 다음 줄로 넘기고 필드 줄을
            // 글자 높이의 빈 줄로 남긴다(합성 field_over19: 표 바깥 폭이 줄보다 19HU 넓으면
            // 표가 160%·10pt 빈 줄 1600HU 만큼 아래). 줄 맨 앞 개체는 넘쳐도 그 줄에 둔다.
            let mut line_has_anchor = false;

            for (utf16_start, occupied) in inline_sizes.iter().copied() {
                // 폭 없는 앵커도 이미 넘친 개체 뒤에는 새 줄에 속한다.
                // 앞 앵커만 남기고 뒤 앵커를 건너뛰면 말미의 정상 글자 줄을 잃는다.
                let (ctrl_width, ctrl_height) = occupied.unwrap_or((0, 0));
                if (line_width > 0 || line_has_anchor)
                    && line_width + ctrl_width > max_line_width(line_specs.len())
                {
                    storage.push(&mut line_specs, (line_start, line_width, line_height))?;
                    line_start = utf16_start;
                    line_width = 0;
                    line_height = 0;
                    line_has_anchor = false;
                }
                line_has_anchor |= occupied.is_none();
                line_width += ctrl_width;
                line_height = line_height.max(ctrl_height);
            }
            storage.push(&mut line_specs, (line_start, line_width, line_height))?;

            let fresh_tac_metric = crate::renderer::tac_table_affect_line_spacing_metrics(
                para, dpi, styles, para_style,
            );
            let orig_line_segs = storage.collect(para.line_segs.iter().cloned())?;
            let mut new_line_segs = storage.vec(line_specs.len())?;
            // 개체만 있는 줄도 줄간격 기준은 **그 문단의 글자모양 크기**다. 한컴은 개체 높이를
            // line_height 에만 반영하고 spacing 은 글자 높이로 계산한다(정답지 개체 줄 18/18:
            // 165%·14pt 문단의 표 줄 spacing 912 = 1400×0.65, 160%·10pt 문단의 그림 줄 600 = 1000×0.6).
            // 0.0 을 넘기면 내부 기본 12px(900 HU)로 떨어져 585 가 되고, 쪽마다 327 HU 씩 덜 쌓인다.
            //
            // 음수 Percent 간격은 글자 크기에 대한 줄 전진 감소량이다.
            // 저장 줄 사이의 보충 줄에서도 실제 글자 크기로 환산해야 한다.
            // 양수 간격의 저장-사다리 호환 경로는 이번 압축 간격 보정과 분리한다.
            let negative_percent_spacing =
                matches!(ls_type, LineSpacingType::Percent) && ls_value < 100.0;
            let paragraph_font_px = if object_line_font_basis || negative_percent_spacing {
                paragraph_font_size_px(para, styles).unwrap_or(12.0)
            } else {
                0.0
            };
            for (line_idx, (start_pos, _line_width, height_hwp)) in
                line_specs.into_iter().enumerate()
            {
                let mut seg = make_line_seg(start_pos, paragraph_font_px);
                if let Some(template) = orig_line_segs
                    .get(line_idx)
                    .or_else(|| orig_line_segs.first())
                {
                    seg.line_spacing = template.line_spacing;
                    seg.segment_width = if template.segment_width > 0 {
                        template.segment_width
                    } else {
                        seg_width_hwp
                    };
                    seg.tag = if template.tag != 0 {
                        template.tag
                    } else {
                        seg.tag
                    };
                }
                apply_inline_control_line_height(&mut seg, height_hwp);
                if let Some((_, leading)) = fresh_tac_metric {
                    seg.line_spacing = crate::renderer::px_to_hwpunit(leading, dpi);
                }
                word_compat_object_row(para, styles, ls_type, dpi, &mut seg, height_hwp);
                storage.push(&mut new_line_segs, seg)?;
            }

            if split_stale_cell_reflow {
                apply_reflowed_equation_row_metrics(
                    para,
                    &mut new_line_segs,
                    styles,
                    ls_type,
                    ls_value,
                    dpi,
                );
            }
            let mut vpos = orig.as_ref().map(|ls| ls.vertical_pos).unwrap_or(0);
            for seg in &mut new_line_segs {
                seg.vertical_pos = vpos;
                vpos += seg.line_height.saturating_add(seg.line_spacing);
            }
            mark_indented_lines(
                &mut new_line_segs,
                0,
                para_style,
                &orig_line_segs,
                seg_width_hwp,
            );
            para.replace_line_segs(new_line_segs);
        } else {
            // 빈 문단도 활성 글자 모양의 크기로 줄을 만든다. 앞 문단 LINE_SEG의
            // 치수를 복사하면 TAC 그림 높이까지 상속되므로 vpos 원점만 보존한다.
            let font_size = paragraph_font_size_px(para, styles).unwrap_or(12.0);
            // [#8582] 워드 호환 문서의 빈 문단은 끝 표지(영문 슬롯 글꼴)의 배율로 잰다.
            let font_size = word_compat_line_font_size(para, styles, ls_type, 0..0, true)
                .map_or(font_size, |scaled| font_size.max(scaled));
            let mut seg = make_line_seg(0, font_size);
            if let Some(frame) = unstored_bordered_empty_row(para, styles, dpi) {
                // 글자 크기와 기준선은 원래 값이다. 글자 영역과 간격에만 테두리가 참여한다.
                seg.text_height = frame.text_height;
                seg.line_spacing = frame.line_spacing;
            }
            if let Some(template) = orig.as_ref() {
                seg.vertical_pos = template.vertical_pos;
                // 폭0인 빈 floating table 호스트는 개체 앵커다. 본문 글줄의
                // 가용 폭으로 바꾸면 저장 후 바깥 여백의 소유가 사라진다.
                // TAC와 글자가 있는 호스트는 위의 실제 글줄 경로를 따른다.
                if template.segment_width == 0
                    && matches!(para.controls.as_slice(), [Control::Table(table)]
                        if !table.common.treat_as_char)
                {
                    seg.segment_width = 0;
                }
            }
            if let Some(height_hwp) = inline_control_line_height_hwp(para) {
                apply_inline_control_line_height(&mut seg, height_hwp);
                word_compat_object_row(para, styles, ls_type, dpi, &mut seg, height_hwp);
            }
            // 덧말만 든 문단도 글자 있는 줄처럼 덧말 높이·기준선·간격을 쓴다(한컴 12.30 저장 줄).
            if let Some((height_hwp, baseline)) =
                inline_control_flow::empty_text_ruby_row(para, styles)
            {
                if height_hwp > seg.line_height {
                    apply_inline_control_line_height(&mut seg, height_hwp);
                    seg.baseline_distance = baseline;
                    seg.line_spacing = compute_line_spacing_hwp(ls_type, ls_value, height_hwp, dpi);
                }
            }
            mark_indented_lines(
                std::slice::from_mut(&mut seg),
                0,
                para_style,
                &para.line_segs,
                seg_width_hwp,
            );
            para.replace_line_segs(storage.collect([seg])?);
        }
        return Ok(false);
    }

    // The frame owns physical-row recurrence only for an ordinary scalar
    // reflow. Stored-prefix edits, split-cell recovery, empty paragraphs, and
    // inline controls retain their established specialized paths below.
    let frame_eligible = !split_stale_cell_reflow
        && preserve_prefix_for_edit.is_none()
        && !para.text.is_empty()
        && para.controls.is_empty();
    if frame_eligible {
        // 편집 프레임과 렌더 프레임이 이제 같은 상자에서 나온다 — 종전엔 이쪽만
        // `0..seg_width_hwp`(문단 기준, 미스냅)라 열 기준 렌더 프레임과 어긋났다.
        let mut frame =
            paragraph_box.frame(orig.as_ref().map(|line| line.vertical_pos).unwrap_or(0));
        // [#7407] 읽기 경로가 #7416의 과소충전으로 거절하는 저장 줄은 내어쓰기
        // 비트도 재사용할 수 없다. 같은 프레임에 현재 문단 모양으로 새 줄을 낸다.
        let discard_stored_rows = if stored_rows_suppress_indentation(
            &para.line_segs,
            para_style.map_or(0.0, |style| style.indent),
        ) && !para.stored_text_partition_is_dirty()
            && !stored_rows_require_external_geometry(para, &frame, &[], false)
        {
            let composed = super::try_compose_paragraph_scoped(
                para,
                styles.supplemental_metrics.is_some(),
                Some(styles),
                storage,
            )?;
            composed.lines.len() == para.line_segs.len()
                && super::stored_rows_underfill_inside_token_with_storage(
                    &composed,
                    para,
                    paragraph_box.width_px(dpi),
                    styles,
                    storage,
                )?
        } else {
            false
        };
        let projected = if discard_stored_rows {
            try_fill_frame_after_discarding_stored_rows(para, &mut frame, styles, dpi, storage)?
        } else {
            try_layout_paragraph_in_frame_impl(
                para,
                &mut frame,
                styles,
                dpi,
                true,
                FrameStart::Scalar(0),
                FramePurpose::Body,
                storage,
            )?
        };
        if let Some(projected) = projected {
            para.replace_line_segs_with_space_metrics(
                projected,
                frame.try_project_space_metrics_since(0, storage)?,
            );
            return Ok(false);
        }
    }

    let mut text_chars = storage.collect(styles.body_chars(&para.text))?;
    // 필드는 공백을 건너뛰는 줄 경계가 아닌 원자 토큰이다. 토큰화 전용
    // 필드 마커로 투영하며 원문과 모델 축은 바꾸지 않는다.
    for (position, _) in &para.layout_field_values {
        if let Some(character) = text_chars.get_mut(*position) {
            *character = '\u{0015}';
        }
    }

    let text_len = text_chars.len();
    // The synthesized row for a leading TAC table owns its outer width before
    // the common fill decides which of its trailing spaces fit on that row.
    // A floating table shares the host in #9062. Its separate placement already
    // reserves the space below the inline title and the following text.
    // [#10183] 자리차지 표 앵커와 줄 머리 TAC 표가 함께 있고 TAC 표 뒤에 글이 이어지는
    // 문단도 같은 합성 행이 표 폭을 소유한다. 표 앞에는 공백과 폭 없는 앵커만 올 수 있다.
    // 자리차지 표가 없는 `[TAC 표]글` 셀 문단은 기존 개체 배치 경로가 한/글 저장 줄과
    // 같은 두 줄을 만든다(container_charts inline-anchor 독립 HWP).
    // 한/글 2020 Print(36383989 pi=7 `[자리차지 표][공백][TAC 표][공백 4]나. …`):
    // 표 뒤 공백 2개가 첫 줄 끝에 걸리고 다음 줄은 공백 2개 + `나.`(x 90.8px)로 시작한다.
    // 자리차지 표는 별도 배치가 높이를 예약한다. 같은 문단의 글자 취급 표는
    // 앞뒤 글과 함께 줄 폭을 소비하므로 편집 전 줄 기록이 있어도 다시 채운다.
    let mixed_table_text = text_chars.iter().any(|ch| !ch.is_whitespace())
        && para.controls.iter().any(|c| matches!(c, Control::Table(t)
            if !t.common.treat_as_char && t.common.text_wrap == crate::model::shape::TextWrap::TopAndBottom))
        && supports_tac_table_band_frame_controls_with_floating_tables(para);
    let inline_controls = if mixed_table_text || para.line_segs.is_empty()
        && ((crate::renderer::tac_table_host_text_is_line_tail(para)
            && text_chars.iter().all(|ch| *ch == ' ')
            && !para.controls.iter().any(
                |control| matches!(control, Control::Table(table) if !table.common.treat_as_char),
            ))
            || (text_chars.iter().any(|ch| !ch.is_whitespace())
                && para.controls.iter().any(
                    |control| matches!(control, Control::Table(table) if !table.common.treat_as_char),
                )
                && supports_tac_table_band_frame_controls_with_floating_tables(para)
                && leading_tac_table_follows_only_blank_text(para, &text_chars)))
    {
        flow_inline_controls_with_tac_tables_with_storage(para, styles, dpi, storage)?
    } else {
        flow_inline_controls_with_storage(para, styles, storage)?
    };

    // 문단 스타일에서 들여쓰기 및 줄 나눔 설정 조회 (들여쓰기는 목록 마커를 얹은 값)
    let para_style = styles.para_styles.get(para.para_shape_id as usize);
    let english_break_unit = para_style.map(|s| s.english_break_unit).unwrap_or(0);
    let korean_break_unit = para_style.map(|s| s.korean_break_unit).unwrap_or(0);
    let condense_min_space = para_style.map(|s| s.condense_min_space).unwrap_or(0);

    // 토큰화 → 줄 채움 → LineSeg 생성
    let reflow_space_metric = if split_stale_cell_reflow {
        SpaceMetric::HancomRegenerated
    } else {
        SpaceMetric::Stored
    };
    let mut tokens = try_tokenize_paragraph_with_regenerated_space_metric(
        &text_chars,
        &para.char_offsets,
        &para.char_shapes,
        styles,
        english_break_unit,
        korean_break_unit,
        // 종전 동작 보존: 이 인자가 곧 공백 규칙이었다.
        reflow_space_metric,
        &inline_controls,
        para.control_mask & (1 << 0x18) != 0,
        SourceScalars::of(para),
        storage,
    )?;
    apply_resolved_field_tokens_with_storage(para, styles, &inline_controls, &mut tokens, storage)?;
    apply_auto_left_tab_targets(&mut tokens, para_style);
    let prepared_kerning = prepare_paragraph_kerning(
        para,
        &text_chars,
        styles,
        reflow_space_metric,
        &inline_controls,
    )
    .and_then(|prepared| {
        apply_paragraph_kerning_to_tokens(&mut tokens, &prepared.measurement).map(|_| prepared)
    });
    // 저장 LINE_SEG 기반 incremental edit는 앞선 줄을 유지한다. LINE_SEG start가 현재
    // char_offsets와 token 경계 모두에 정확히 대응할 때만 suffix reflow를 허용한다.
    // 그렇지 않으면 (HWPX 합성 boundary, inline control, token 내부 boundary 등) full
    // reflow가 보수적인 경로다.
    let original_line_segs = storage.collect(para.line_segs.iter().cloned())?;
    let token_start_idx = |token: &BreakToken| match token {
        BreakToken::Text { start_idx, .. } => *start_idx,
        BreakToken::DiscretionaryHyphen { idx, .. }
        | BreakToken::Space { idx, .. }
        | BreakToken::Tab { idx, .. }
        | BreakToken::LineBreak { idx } => *idx,
    };
    let mut preserved_prefix = Vec::new();
    let mut reflow_start_idx = 0usize;
    let mut reflow_is_first_line = true;
    let mut token_start = 0usize;
    // `DocumentCore::new_empty()`의 기본 source_format도 Hwp이므로 형식만으로는
    // 합성 test/new-document LineSeg를 native 저장 경계로 오인할 수 없다. 실제 HWP
    // LINE_SEG가 가진 line-height와, 0에서 시작해 엄격히 증가하는 start가 모두
    // 있어야 prefix를 권위 경계로 채택한다. 범위 삭제는 삭제된 여러 줄을 같은
    // start로 접을 수 있으므로 duplicate/역행 경계는 full reflow가 안전하다.
    let authoritative_line_seg_prefix = has_valid_orig
        && original_line_segs
            .first()
            .is_some_and(|seg| seg.text_start == 0)
        && original_line_segs
            .windows(2)
            .all(|pair| pair[0].text_start < pair[1].text_start);
    if para.controls.is_empty() && authoritative_line_seg_prefix {
        if let Some(edit_char_offset) = preserve_prefix_for_edit {
            // Delete-at-end는 삭제 뒤 `char_offsets`에 caret 위치가 없지만, 텍스트
            // UTF-16 끝은 정확한 token boundary다. 삭제된 마지막 글자가 있던 줄의
            // 앞줄부터 다시 채워야 5→4 shrink도 표현할 수 있다.
            let edit_is_document_end = edit_char_offset == text_len;
            let edit_utf16 = para
                .char_offsets
                .get(edit_char_offset)
                .copied()
                .or_else(|| edit_is_document_end.then(|| para.text.encode_utf16().count() as u32));
            let affected_line = edit_utf16.and_then(|offset| {
                let line = original_line_segs
                    .iter()
                    .rposition(|seg| seg.text_start <= offset)?;
                if edit_is_document_end && original_line_segs[line].text_start < offset {
                    // 삭제 대상이 들어 있던 마지막 줄도 다시 채워야 직전 줄에
                    // 합쳐질 수 있다. line=0이면 prefix 없이 full reflow한다.
                    line.checked_sub(1)
                } else {
                    Some(line)
                }
            });
            if let Some(affected_line) = affected_line.filter(|line| *line > 0) {
                let reflow_utf16 = original_line_segs[affected_line].text_start;
                let reflow_char_idx = para
                    .char_offsets
                    .iter()
                    .position(|offset| *offset == reflow_utf16);
                let suffix_token_start = reflow_char_idx.and_then(|char_idx| {
                    tokens
                        .iter()
                        .position(|token| token_start_idx(token) == char_idx)
                        .map(|token_idx| (char_idx, token_idx))
                });
                if let Some((char_idx, token_idx)) = suffix_token_start {
                    preserved_prefix =
                        storage.collect(original_line_segs[..affected_line].iter().cloned())?;
                    reflow_start_idx = char_idx;
                    reflow_is_first_line = false;
                    token_start = token_idx;
                }
            }
        }
    }

    let mut kerning_transaction = prepared_kerning
        .as_ref()
        .map(|prepared| prepared.context.layout_session());
    let mut kerning_break_session = prepared_kerning.as_ref().and_then(|prepared| {
        crate::renderer::kerning::KerningParagraphBreakSession::new(
            &para.text,
            &prepared.scalar_styles,
            &prepared.hard_boundaries,
            &prepared.measurement,
            kerning_transaction.as_mut()?,
        )
        .ok()
    });
    let gaps = paragraph_gaps(para, &text_chars, styles, storage)?;
    // 줄 채움과 개체 줄 판정이 같은 탭 규칙을 소비한다.
    let tabs = TabFill::for_paragraph(para_style, indent_px, available_width_px)
        .with_stop_overflow_wraps(styles);
    let mut line_breaks = try_fill_lines(
        &tokens[token_start..],
        &text_chars,
        available_width_px,
        indent_px,
        tabs,
        korean_break_unit,
        condense_min_space,
        &try_resolved_paragraph_letter_spacing(
            para,
            &text_chars,
            styles,
            reflow_space_metric,
            storage,
        )?,
        &gaps,
        reflow_start_idx,
        reflow_is_first_line,
        // A split supplies the new cell's physical box, just like Frame fill.
        // The legacy scalar estimate tolerance must not admit a token beyond
        // that box and change the persisted logical row partition.
        !split_stale_cell_reflow,
        kerning_break_session.as_mut(),
        storage,
    )?;
    let kerning_failed = kerning_break_session
        .as_ref()
        .and_then(|session| session.failed_reason())
        .is_some();
    drop(kerning_break_session);
    drop(kerning_transaction);
    if kerning_failed {
        line_breaks = try_fill_lines(
            &tokens[token_start..],
            &text_chars,
            available_width_px,
            indent_px,
            tabs,
            korean_break_unit,
            condense_min_space,
            &try_resolved_paragraph_letter_spacing(
                para,
                &text_chars,
                styles,
                reflow_space_metric,
                storage,
            )?,
            &gaps,
            reflow_start_idx,
            reflow_is_first_line,
            !split_stale_cell_reflow,
            None,
            storage,
        )?;
    }
    // TAC 표의 호스트를 편집하면 이전 줄 경계는 더 이상 권위가 없다.
    // 표 앞의 실제 텍스트와 표가 남은 폭에 함께 들어가는지 판정하고, 실패하면
    // 표 앵커에서 물리 줄을 발행한다. 배치도 그 줄을 소유 줄로 사용한다 (#7491).
    // 기존 셀 분할 경로와 달리 저장본에서 들여쓰지 않은 본문 표 호스트는 새로
    // 발행할 bit20 기록과 같은 폭을 사용한다 (#6190 편집 후 한컴 PDF).
    let edited_tac_table = tac_table_band_count(para).is_some_and(|tables| tables > 0);
    let table_indent_px = if edited_tac_table
        && reflow_indentation_pattern(para_style, &original_line_segs, seg_width_hwp)
            == (false, false)
    {
        0.0
    } else {
        indent_px
    };
    // [#10968] 떠 있는 개체가 함께 있는 표 문단도 표만 있는 문단과 같은 판정으로 나눈다.
    // 글 속 개체를 모두 놓고 글자 하나가 들어갈 자리도 없으면 표가 글과 줄을 나눠 쓰지 못한다. 개체 자리
    // 글자가 글에 든 HWP3 문단은 그 글자의 폭까지 센다. 둘 다 기존 줄 나눔에 둔다.
    let beside_floats = has_inline_table_beside_width_neutral_floats(para)
        && !text_chars.contains(&'\u{FFFC}')
        && {
            let objects: i32 = para
                .controls
                .iter()
                .filter_map(|control| inline_control_occupied_size_hwp(control, styles, dpi))
                .map(|(width, _)| width)
                .sum();
            let letter = to_hwp(paragraph_font_size_px(para, styles).unwrap_or(12.0));
            objects.saturating_add(letter) <= to_hwp(available_width_px)
        };
    let edited_tac_table = edited_tac_table || beside_floats;
    let table_indent_px = if beside_floats
        && reflow_indentation_pattern(para_style, &original_line_segs, seg_width_hwp)
            == (false, false)
    {
        0.0
    } else {
        table_indent_px
    };
    // 실제 측정한 표 본체와 바깥 여백을 줄 폭과 줄 높이에서 함께 사용한다.
    // 개체 줄은 개체 자신의 원시 위치에서 시작한다. 뒤 글자 위치(`char_offsets`)로
    // 시작하면 저장 줄 경계가 개체 뒤에 놓여 개체가 앞 줄 끝에 남는다.
    let terminal_inline_control = para
        .controls
        .iter()
        .zip(para.try_control_text_positions(storage)?)
        .any(|(control, position)| position == text_len && control.is_treat_as_char_object());
    let occupied_controls: Vec<_> = if split_stale_cell_reflow
        || edited_tac_table
        || terminal_inline_control
        || inline_controls.is_empty()
    {
        para.controls
            .iter()
            .zip(para.control_text_positions())
            .zip(para.control_utf16_positions())
            .filter_map(|((control, position), utf16_start)| {
                let (width, height) = inline_control_occupied_size_hwp(control, styles, dpi)?;
                Some((position, utf16_start, width, height))
            })
            .collect()
    } else {
        Vec::new()
    };
    // 마지막 글자 뒤의 글자처럼 취급 개체는 뒤 글자가 없어 채움 토큰에 폭이 실리지 않는다
    // (`flow_inline_controls`). 채움이 그 앞에서 줄을 나눌 수 없으므로 표와 같은 개체 줄
    // 판정을 받는다. 판정이 없으면 넓은 그림이 앞 글자와 한 줄에 남아 오른쪽 여백을 넘는다.
    let forced_inline_line =
        (split_stale_cell_reflow || edited_tac_table || terminal_inline_control)
            .then(|| {
                inline_control_requires_own_line(
                    para,
                    &occupied_controls,
                    &text_chars,
                    &line_breaks,
                    available_width_px,
                    table_indent_px,
                    tabs,
                    reflow_is_first_line,
                    styles,
                    reflow_space_metric,
                )
            })
            .flatten();
    // 위 채움은 표 폭을 모른다(#3211). 표 옆 글이 줄을 넘으면 저장 줄이 없는 표 문단과
    // 같은 채움(#7160)으로 다시 나눈다. 표 폭도 줄 폭에 들어가 남은 자리만큼만 담는다.
    // 폭을 채우는 표가 새 줄을 차지해도 그 뒤의 글은 같은 채움이 줄을 정해야 한다.
    // 표 앞에서 한 번 자르기만 하면 표 뒤 공백이 모두 다음 줄로 밀리거나 모두
    // 표에 붙어, 뒤 글줄의 시작 위치와 글자 모양이 입력 길이에 따라 바뀐다.
    let full_row_with_tail = forced_inline_line.is_some_and(|(position, ..)| {
        occupied_controls
            .iter()
            .any(|&(at, _, width, _)| at == position && width >= to_hwp(available_width_px))
            && text_chars[position..].iter().any(|ch| !ch.is_whitespace())
    });
    // 줄 기록이 없는 문단은 표가 글 옆에 놓일 때만 배치가 이 줄을 쓴다. 줄 폭을 거의 채우는
    // 표는 배치가 블록으로 따로 놓으므로 글 줄을 그대로 둔다.
    let had_stored_lines = orig
        .as_ref()
        .is_some_and(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0);
    let tables_share_rows = || {
        para.controls.iter().all(|control| match control {
            Control::Table(table) if table.common.treat_as_char => {
                crate::renderer::height_measurer::is_tac_table_inline(
                    table,
                    seg_width_hwp,
                    &para.text,
                    &para.controls,
                )
            }
            _ => true,
        })
    };
    if edited_tac_table
        && (had_stored_lines || tables_share_rows())
        && !split_stale_cell_reflow
        && (full_row_with_tail
            || (forced_inline_line.is_none()
                && inline_table_row_overflows(
                    para,
                    &occupied_controls,
                    &text_chars,
                    &line_breaks,
                    available_width_px,
                    table_indent_px,
                    styles,
                    reflow_space_metric,
                )))
    {
        let mut input = storage.clone_record(para)?;
        input.line_segs.clear();
        let mut frame = paragraph_box.frame(orig.as_ref().map_or(0, |line| line.vertical_pos));
        if let Some(mut lines) = try_layout_paragraph_in_frame_impl(
            &input,
            &mut frame,
            styles,
            dpi,
            true,
            FrameStart::Scalar(0),
            if beside_floats {
                FramePurpose::EditedInlineTable
            } else {
                FramePurpose::Body
            },
            storage,
        )? {
            // 위 채움처럼 원래 줄의 표시를 잇는다. 채움이 붙인 구현 표시를 그대로 두면
            // 저장되던 줄이 HWPX에서 빠지고, 그릴 때 줄을 다시 나눠 기록과 어긋난다.
            // 저장된 줄이 없던 문단에는 그 표시를 남긴다.
            if had_stored_lines {
                for line in &mut lines {
                    line.tag &= !LineSeg::TAG_IMPLEMENTATION_PROPERTY;
                }
            }
            para.replace_line_segs_with_space_metrics(
                lines,
                frame.try_project_space_metrics_since(0, storage)?,
            );
            return Ok(false);
        }
    }
    let floating_anchors = floating_anchor_char_font_sizes_with_storage(para, styles, storage)?;
    let header_footer_anchors = header_footer_anchor_font_sizes(para, styles, storage)?;
    let preserved_prefix_len = preserved_prefix.len();
    let mut new_line_segs: Vec<LineSeg> = preserved_prefix;
    for (line_idx, lb) in line_breaks.iter().enumerate() {
        storage.reserve(&mut new_line_segs, 3)?;
        let utf16_start = if new_line_segs.is_empty() {
            0 // 첫 번째 줄의 text_start는 항상 0 (문단 시작)
        } else {
            match forced_inline_line {
                Some((position, control_start, ..)) if position == lb.start_idx => control_start,
                _ => line_start_utf16_offset(para, lb.start_idx, &inline_controls),
            }
        };
        let fs = if lb.max_font_size > 0.0 && !zero_size_paragraph {
            lb.max_font_size
        } else if lb.start_idx == text_len && text_chars.last() == Some(&'\n') {
            // 강제 개행 뒤의 빈 줄은 문단 끝 문자의 크기를 쓴다. 앞 줄의
            // 가시 글자나 구조 제어문자의 크기를 문단 최대값으로 물려받지 않는다.
            paragraph_end_font_size_px(para, styles)
        } else {
            paragraph_font_size_px(para, styles).unwrap_or(12.0)
        };
        // 줄 안에 놓인 비-글자취급 개체의 기준 문자도 그 줄의 글자다.
        let fs = fs.max(floating_anchor_font_size_px(
            &floating_anchors,
            lb.start_idx..lb.end_idx,
            lb.end_idx == text_len,
            text_len,
        ));
        let fs = fs.max(floating_anchor_font_size_px(
            &header_footer_anchors,
            lb.start_idx..lb.end_idx,
            line_idx + 1 == line_breaks.len(),
            text_len,
        ));
        let fs = if line_idx + 1 == line_breaks.len() {
            fs.max(paragraph_end_font_size_px(para, styles))
        } else {
            fs
        };
        // [#8582] 워드 호환 문서는 글꼴별 배율로 잰 글자 크기를 줄 높이에 쓴다.
        let fs = word_compat_line_font_size(
            para,
            styles,
            ls_type,
            lb.start_idx..lb.end_idx,
            line_idx + 1 == line_breaks.len(),
        )
        .map_or(fs, |scaled| fs.max(scaled));
        let mut text_seg = make_line_seg(utf16_start, fs);
        if preserved_prefix_len == 0 && line_breaks.len() == 1 {
            if let Some(bordered) = unstored_bordered_char_frame(para, styles, dpi) {
                if bordered.line_height == text_seg.line_height {
                    text_seg.text_height = bordered.text_height;
                    text_seg.line_spacing = bordered.line_spacing;
                }
            }
        }
        if line_idx + 1 == line_breaks.len() {
            let extra =
                word_compat_last_line_extra_px(para, styles, ls_type, lb.start_idx..lb.end_idx);
            if extra > 0.0 {
                text_seg.line_height += round_px_to_hwpunit(extra, dpi);
                text_seg.text_height = text_seg.line_height;
            }
        }
        // A control assigned its own row after this text prefix owns that
        // row's height only. A terminal anchor can also equal text_len; the
        // general last-line ownership rule must not reserve it in both rows.
        // 글자 위치 0 의 개체 줄은 앞 필드 시작이 첫 줄을 소유할 때만 발행된다
        // (`field_led_leading_control`). 첫 줄은 필드 시작만 담고 개체는 다음 줄이다.
        let field_led_row =
            line_idx == 0 && forced_inline_line.is_some_and(|(position, ..)| position == 0);
        let control_after_text = field_led_row
            || forced_inline_line.is_some_and(|(position, ..)| {
                position > lb.start_idx
                    && (position < lb.end_idx
                        || (position == lb.end_idx && line_idx + 1 == line_breaks.len()))
            });
        if !field_led_row
            && forced_inline_line.is_some_and(|(position, ..)| position == lb.start_idx)
        {
            let (_, _, height_hwp, _) = forced_inline_line.expect("checked inline control");
            apply_inline_control_line_height(&mut text_seg, height_hwp);
        }
        let line_controls = inline_controls
            .iter()
            .filter(|control| {
                inline_control_flow::owns_line(control, lb, text_len)
                    && !(control_after_text
                        && forced_inline_line
                            .is_some_and(|(position, ..)| position == control.char_position))
            })
            // 별도 줄로 분리된 개체 높이는 앞 텍스트 줄에 중복 계상하지 않는다.
            .filter(|control| {
                !forced_inline_line.is_some_and(|(position, start, ..)| {
                    position > lb.start_idx && start == control.utf16_position
                })
            });
        if let Some(control) = line_controls
            .clone()
            .max_by_key(|control| (control.height_hwp, control.baseline_distance_hwp))
        {
            let inline_owns_row_height = control.height_hwp > text_seg.line_height;
            apply_inline_control_line_height(&mut text_seg, control.height_hwp);
            if inline_owns_row_height {
                text_seg.baseline_distance = line_controls
                    .map(FlowInlineControl::ascent_hwp)
                    .max()
                    .unwrap_or(text_seg.baseline_distance);
                // 프레임 채움과 같이 줄 간격에 참여하는 개체(덧말 등)는 그 높이로 간격을 잰다.
                if let Some(height) = control.spacing_height_hwp {
                    text_seg.line_spacing = compute_line_spacing_hwp(
                        ls_type,
                        ls_value,
                        text_seg.line_height.max(height),
                        dpi,
                    );
                }
            }
        }
        new_line_segs.push(text_seg);

        // control이 text line 한가운데/끝에 있으면 먼저 text prefix를 확정하고,
        // control offset에서 다음 LineSeg를 삽입한다. 단순히 vector 끝에 붙이면
        // 중간 nested table 뒤의 text가 control보다 앞에서 그려진다.
        if control_after_text {
            let (_, control_start, height_hwp, _) =
                forced_inline_line.expect("checked inline control");
            let mut control_seg = make_line_seg(control_start, fs);
            apply_inline_control_line_height(&mut control_seg, height_hwp);
            new_line_segs.push(control_seg);
        }
        if let Some((position, _, _, true)) = forced_inline_line
            .filter(|(position, ..)| control_after_text || *position == lb.start_idx)
        {
            new_line_segs.push(make_line_seg(
                char_index_to_utf16_offset(para, position),
                fs,
            ));
        }
    }

    if new_line_segs.is_empty() {
        storage.reserve(&mut new_line_segs, 1)?;
        let font_size = paragraph_font_size_px(para, styles).unwrap_or(12.0);
        let font_size = word_compat_line_font_size(para, styles, ls_type, 0..0, true)
            .map_or(font_size, |scaled| font_size.max(scaled));
        new_line_segs.push(make_line_seg(0, font_size));
    }

    if let Some(line) = line_breaks.last().filter(|_| {
        occupied_controls.len() > 1
            && text_len > 0
            && inline_controls.is_empty()
            && occupied_controls
                .iter()
                .all(|(position, ..)| *position == text_len)
    }) {
        // A terminal sequence has distinct object slots even though all of
        // them share the same scalar offset. Reflow the physical rows in slot
        // order so their heights cannot consume the preceding text line.
        let scope = ParagraphMetricScope::new(&text_chars, styles)
            .with_space_metric(reflow_space_metric)
            .with_source_scalars(SourceScalars::of(para));
        let text: String = text_chars[line.start_idx..line.end_idx].iter().collect();
        let mut width = to_hwp(measure_token_width(
            &scope,
            &text,
            line.start_idx,
            &para.char_offsets,
            &para.char_shapes,
            styles,
            0,
            &[],
        ));
        for &(_, start, object_width, height) in &occupied_controls {
            let indent = if new_line_segs.len() == 1 && reflow_is_first_line {
                table_indent_px.max(0.0)
            } else {
                (-table_indent_px).max(0.0)
            };
            let available = to_hwp((available_width_px - indent).max(1.0));
            if width > 0
                && width.saturating_add(object_width)
                    > available.saturating_add(line_break_tolerance_hwp(available))
            {
                storage.reserve(&mut new_line_segs, 1)?;
                new_line_segs.push(make_line_seg(start, line.max_font_size));
                width = 0;
            }
            if let Some(seg) = new_line_segs.last_mut() {
                apply_inline_control_line_height(seg, height);
            }
            width = width.saturating_add(object_width);
        }
    } else if forced_inline_line.is_none() {
        // 표는 글 흐름 목록(`inline_controls`)에 없다. 그 목록에 그림·수식·각주가 있어도 같은
        // 줄의 표 높이는 여기서 싣는다. 빠지면 줄이 표보다 낮아 뒤 문단이 위로 붙는다.
        let mut row_heights = Vec::new();
        if inline_controls.is_empty() {
            storage.reserve(&mut row_heights, occupied_controls.len())?;
            row_heights.extend(
                occupied_controls
                    .iter()
                    .map(|&(position, _, _, height)| (position, height)),
            );
        } else {
            for (control, position) in para
                .controls
                .iter()
                .zip(para.try_control_text_positions(storage)?)
            {
                if !matches!(control, Control::Table(_)) {
                    continue;
                }
                if let Some((_, height)) =
                    inline_control_occupied_size_hwp_with_storage(control, styles, dpi, storage)?
                {
                    storage.push(&mut row_heights, (position, height))?;
                }
            }
        }
        for (position, height_hwp) in row_heights {
            // 명시적 개행으로 정해진 개체 줄에 높이를 싣는다. 최초 줄에 일괄
            // 적용하면 표 앞 제목이 표 줄로 오인되어 표 뒤로 재배치된다.
            let line_index = line_breaks
                .iter()
                .rposition(|line| line.start_idx <= position)
                .unwrap_or(0);
            if let Some(seg) = new_line_segs.get_mut(preserved_prefix_len + line_index) {
                apply_inline_control_line_height(seg, height_hwp);
            }
        }
    }

    if split_stale_cell_reflow {
        apply_reflowed_equation_row_metrics(
            para,
            &mut new_line_segs,
            styles,
            ls_type,
            ls_value,
            dpi,
        );
    }

    // vertical_pos 누적 계산 (각 줄의 문단 내 Y 오프셋)
    // 원본 첫 LineSeg의 vertical_pos를 보존하여 vpos 체계 연속성 유지
    // (layout.rs의 vpos 보정이 문단 간 vpos 연속성을 가정하므로)
    let mut vpos = if preserved_prefix_len > 0 {
        let last = &new_line_segs[preserved_prefix_len - 1];
        last.vertical_pos
            .saturating_add(last.line_height)
            .saturating_add(last.line_spacing)
    } else {
        orig.as_ref().map(|ls| ls.vertical_pos).unwrap_or(0)
    };
    for i in preserved_prefix_len..new_line_segs.len() {
        new_line_segs[i].vertical_pos = vpos;
        vpos += new_line_segs[i].line_height + new_line_segs[i].line_spacing;
    }
    mark_indented_lines(
        &mut new_line_segs[preserved_prefix_len..],
        preserved_prefix_len,
        para_style,
        &original_line_segs,
        seg_width_hwp,
    );

    let space_metrics =
        storage.collect(new_line_segs.iter().enumerate().map(|(index, line)| {
            let rule = if index < preserved_prefix_len {
                para.line_space_metric(index)
            } else {
                reflow_space_metric
            };
            (line.text_start, rule)
        }))?;
    para.replace_line_segs_with_space_metrics(new_line_segs, space_metrics);
    Ok(preserved_prefix_len > 0)
}

/// 구역 내 문단들의 vertical_pos를 순차적으로 재계산한다.
///
/// `start_para`부터 구역 끝까지 각 문단의 vpos를 이전 문단의 vpos_end 기준으로 재계산.
/// 표 등 특수 문단의 line_height는 보존하고 vpos만 갱신한다.
///
/// [Task #2299] 저장 vpos 리셋(단/쪽 경계 인코딩) 보존: 편집발 재계산이 구역 전체를
/// 선형 누적 좌표로 이어붙이면 다단 zone 의 단-상대 리셋(급감)이 소멸해
/// typeset(#321/#470/#702)·pagination 의 단/쪽 진행 신호가 무력화된다
/// (shortcut.hwp 앞문단 편집 시 col=[0,1]→[0], 7→9쪽). 현재 문단의 저장 first 가
/// 직전 문단의 "이동 전(저장)" end 보다 감소하면 경계 인코딩으로 보고 delta=0 으로
/// 보존한다. 저장 좌표는 밴드 내 정상 흐름에서 단조 증가하므로 감소 감지에 임계가
/// 필요 없다.
///
/// 좌표 갱신은 경계 성격별로 셋으로 나뉜다.
///
/// - **리셋 경계**: delta=0 보존.
/// - **변조 인접 경계**(현재 문단이 편집 대상 `start_para` 이거나 신규
///   문단(`ignore_reset_range`)이거나, 직전 문단이 그중 하나): 직전 이동 후 end 에
///   문단 여백 gap(spacing_after + spacing_before, 셀 recalc `boundary_gaps` 동일
///   산식)을 더해 다시 잇는다. reflow/신규 생성으로 저장 gap 이 소실된 경계라
///   스타일에서 재유도한다. gap 없는 abutment 는 문단 간격을 압축해 near-top
///   리셋(#1086/#1921)의 `prev_vpos_end > 60000` 임계를 무너뜨렸다
///   (SO-SUEOP.hwpx 46→44).
///   단, 편집 문단(`start_para`)에서 이어진 변조 구간 **바로 뒤의 원본 문단**은
///   저장 gap 이 살아 있다 — 그 문단의 저장 first 와 편집 전 저장 end
///   (`start_stored_end`)의 차가 스타일 gap 보다 크고 그 문단이 문단 기준 자리차지
///   개체(비-TAC, 위아래 배치 표·그림·도형)를 소유하면, 초과분은 그 개체가 첫 글줄을
///   민 점유 높이다. 그런 개체가 없는 문단의 초과분(TAC 호스트 th 관례, 편집 합성 줄
///   따위)은 점유가 아니므로 종전대로 버린다. 글자 편집은 이 점유를 바꾸지
///   않으므로 초과분을 보존해 잇는다(#8440 — 버리면 다음 표가 앞 표와 겹친다).
///   초과분이 없거나 음수면 종전대로 스타일 gap 만 쓴다.
/// - **미변조 연속 경계**: 직전 문단의 delta 를 그대로 캐리해 저장(또는 로드 합성
///   #927) 문단 간격을 정확히 보존한다. 스타일 gap 재유도는 저장 gap 과의
///   오차(px 왕복 절삭 ±1HU, 스타일-저장 불일치)를 밴드 전체에 누적시키고 로드
///   합성 gap-less 체인과도 어긋나므로 쓰지 않는다. delta==0 이면 순수 no-op.
///
/// 리셋 감지는 저장 좌표끼리의 비교여야 한다. 직전 문단이 변조 대상이면 그 end 는
/// 저장 좌표가 아니므로(성장 편집이 다음 문단을 가짜 리셋으로 동결시키고,
/// placeholder 는 기준을 붕괴시킨다) reflow 가 보존하는 **first** 로 비교한다.
/// 미변조 경계는 end 기준을 유지한다(연속 0-first 밴드 감지에 필요).
///
/// placeholder 저지선 2종: ① split/insert/paste 가 방금 만든 신규 문단의 vpos=0 은
/// 경계 인코딩이 아니다 — 보존하면 문단마다 가짜 쪽나눔이 생긴다
/// (test_page_boundary_with_incremental_spacing_increase 핀). 호출자가 신규 구간을
/// `ignore_reset_range` 로 지정하면 보존 없이 흐름에 연결한다(셀 경로
/// `recalculate_cell_paragraph_vpos` 의 ignore_reset_at 과 동일 취지, 다중 삽입을
/// 위해 범위형). ② lineseg 부재였다가 on-demand reflow(#177/#927)로 합성된
/// seg(TAG_IMPLEMENTATION_PROPERTY, #1811)도 보존하지 않는다.
///
/// 줄 전진량은 로드 경로(document.rs 의 vpos 체인)와 동일하게 TAC 호스트
/// 줄(lh>th)을 th 기준으로 센다 — lh 기준이면 인라인 개체 호스트의 end 가 저장
/// 후속 first 를 넘어서 가짜 리셋을 만든다.
pub(crate) fn recalculate_section_vpos(
    paragraphs: &mut [Paragraph],
    start_para: usize,
    ignore_reset_range: Option<std::ops::Range<usize>>,
    start_stored_end: Option<i32>,
    styles: &ResolvedStyleSet,
    dpi: f64,
    is_hwp3_variant: bool,
) {
    // 새 문단을 끼운 편집도 뒤 문단을 옮긴다.
    let edited = start_stored_end.is_some() || ignore_reset_range.is_some();
    recalculate_section_vpos_with_start(
        paragraphs,
        start_para,
        ignore_reset_range,
        SectionReflowStart {
            stored_end: start_stored_end,
            retained_origin: None,
            edited,
            successor_lead: None,
            split_lead: None,
            previous_shape: None,
        },
        styles,
        dpi,
        is_hwp3_variant,
    );
}

/// 문단 모양을 `previous_shape`에서 바꾼 뒤의 재계산. 저장 위치에는 바꾸기 전 문단 간격이 들어 있으므로
/// 자리차지 개체의 높이를 그 간격으로 가려내고, 달라진 간격만큼 옮긴다.
pub(crate) fn recalculate_section_vpos_after_shape_change(
    paragraphs: &mut [Paragraph],
    para_idx: usize,
    stored_end: Option<i32>,
    previous_shape: u16,
    styles: &ResolvedStyleSet,
    dpi: f64,
    is_hwp3_variant: bool,
) {
    recalculate_section_vpos_with_start(
        paragraphs,
        para_idx,
        None,
        SectionReflowStart {
            stored_end,
            retained_origin: None,
            edited: stored_end.is_some(),
            successor_lead: None,
            split_lead: None,
            previous_shape: Some(previous_shape),
        },
        styles,
        dpi,
        is_hwp3_variant,
    );
}

/// `start`가 `host`의 자리차지 표가 다음 쪽으로 넘긴 나머지 높이 아래인가. 쪽 맨 위(0)에서
/// 시작하거나 표 전체보다 아래면 표의 나머지에 이어진 자리가 아니다. 표에 적힌 높이는 첫 쪽
/// 조각만 나타내기도 하므로 행 높이의 합과 견준다. `host_top_and_body`는 옮기기 전 `host` 첫 줄의
/// 자리와 본문 높이다. 첫 조각이 원래 쪽 바닥을 넘어 있으면 저장 위치로 나뉜 자리를 알 수 없어
/// 잇지 않는다.
fn starts_below_split_table(
    host: &Paragraph,
    host_top_and_body: Option<(i64, i32)>,
    start: i32,
) -> bool {
    start > 0
        && host.controls.iter().any(|control| {
            let Control::Table(table) = control else {
                return false;
            };
            if table.page_break == crate::model::table::TablePageBreak::None
                || !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
            {
                return false;
            }
            let rows: i64 = table.get_row_heights().into_iter().map(i64::from).sum();
            let declared = i64::from(table.common.height);
            let first_piece_overflows = declared < rows
                && host_top_and_body.is_some_and(|(top, body)| {
                    top + i64::from(table.common.vertical_offset as i32)
                        + i64::from(table.outer_margin_top)
                        + declared
                        > i64::from(body)
                });
            !first_piece_overflows
                && i64::from(start)
                    <= rows.max(declared)
                        + i64::from(table.outer_margin_top)
                        + i64::from(table.outer_margin_bottom)
        })
}

/// 문단 기준 자리차지 개체가 문단 윗변부터 차지하는 높이(바깥 여백 포함). 여럿이면 가장 깊은 끝이다.
pub(crate) fn para_topbottom_object_extent(para: &Paragraph) -> Option<i32> {
    para.controls
        .iter()
        .filter_map(|control| {
            let (common, top, bottom) = match control {
                Control::Table(table) => (
                    &table.common,
                    table.outer_margin_top,
                    table.outer_margin_bottom,
                ),
                Control::Picture(picture) => (
                    &picture.common,
                    picture.common.margin.top,
                    picture.common.margin.bottom,
                ),
                Control::Shape(shape) => {
                    let common = shape.common();
                    (common, common.margin.top, common.margin.bottom)
                }
                _ => return None,
            };
            if !crate::renderer::float_placement::is_para_topbottom_float(common) {
                return None;
            }
            i32::try_from(
                i64::from(common.vertical_offset as i32).max(0)
                    + i64::from(common.height)
                    + i64::from(top)
                    + i64::from(bottom),
            )
            .ok()
        })
        .max()
}

/// `host`의 표가 바로 뒤에 놓일 글줄을 자기 글줄 끝보다 더 내린 높이. 표가 글줄 아래에 있거나 글 없는 문단의
/// 표여야 하고, `successor`가 그 표의 바깥 상자 끝에 저장돼 있을 때만 센다. `successor`의 글줄이 자기 표
/// 아래에 있으면 그 표가 `host`의 표 바로 아래에서 시작하는지 본다.
fn object_lead_after_host(
    host: &Paragraph,
    successor: &Paragraph,
    stored_end: i32,
    gap: i32,
) -> Option<i32> {
    const ROUNDING_HU: i32 = 10;
    let [line] = host.line_segs.as_slice() else {
        return None;
    };
    let clears_line = host.controls.iter().any(|control| {
        matches!(control, Control::Table(table)
            if crate::renderer::float_placement::is_para_topbottom_float(&table.common)
                && (table.common.vertical_offset as i32 >= line.line_height
                    || host.text.trim().is_empty()))
    });
    let start = successor
        .line_segs
        .first()?
        .vertical_pos
        .saturating_sub(gap);
    let box_end = line
        .vertical_pos
        .saturating_add(para_topbottom_object_extent(host)?);
    let at_box_end = |start: i32| (start - box_end).abs() <= ROUNDING_HU;
    let successor_starts_there = at_box_end(start)
        || para_topbottom_object_extent(successor)
            .is_some_and(|own| at_box_end(start.saturating_sub(own)));
    (clears_line && successor_starts_there && box_end > stored_end).then(|| box_end - stored_end)
}

pub(crate) struct SectionReflowStart {
    pub(crate) stored_end: Option<i32>,
    pub(crate) retained_origin: Option<i32>,
    /// 편집이 뒤 문단을 옮기는가. 문서를 열 때의 재계산은 옮김을 남기지 않는다.
    pub(crate) edited: bool,
    /// 문단을 끼우거나 지우기 전에 [`stored_object_lead`]로 읽은, 바뀐 구간 바로 뒤 문단의 개체 높이.
    pub(crate) successor_lead: Option<i32>,
    /// 개체를 가진 문단을 맨 앞에서 나누거나 빈 문단에 이어 붙이기 전에 [`stored_object_lead`]로 읽은 그 문단의
    /// 개체 높이. 개체와 글줄은 나뉜 뒤쪽 문단이나 이어 붙인 앞 문단이 가져간다. 글줄이 개체 위에 있던 문단은
    /// 0이다.
    pub(crate) split_lead: Option<i32>,
    /// 문단 모양을 바꾼 편집이면 바꾸기 전 모양. 편집 전 저장 간격을 이 모양으로 센다.
    pub(crate) previous_shape: Option<u16>,
}

impl SectionReflowStart {
    /// 문단을 끼우거나 지운 편집. 앞 문단이 바뀌어도 뒤 문단의 글줄은 자기 개체 아래에 남는다.
    pub(crate) fn keeping_lead(stored_end: Option<i32>, successor_lead: Option<i32>) -> Self {
        Self {
            stored_end,
            retained_origin: None,
            edited: true,
            successor_lead,
            split_lead: None,
            previous_shape: None,
        }
    }
}

/// 문단이 가진 문단 기준 자리차지 개체가 첫 글줄을 앞 문단 끝에서 더 내린 높이. 이웃 문단을 끼우거나
/// 지우면 저장 위치의 차이로 다시 셀 수 없으므로 편집하기 전에 읽는다. 그런 개체가 있어도 글줄이 앞 문단에
/// 바로 이어져 있으면 0이다.
pub(crate) fn stored_object_lead(
    paragraphs: &[Paragraph],
    successor: usize,
    styles: &ResolvedStyleSet,
    dpi: f64,
    is_hwp3_variant: bool,
) -> Option<i32> {
    let previous = paragraphs.get(successor.checked_sub(1)?)?;
    let para = paragraphs.get(successor)?;
    let start = para.line_segs.first()?.vertical_pos;
    if !hosts_para_topbottom_object(para) {
        return None;
    }
    let previous_end = paragraph_flow_end(previous)?;
    if start < previous_end {
        return Some(page_start_object_lead(para, styles, dpi));
    }
    let lead = start
        .saturating_sub(previous_end)
        .saturating_sub(paragraph_boundary_gap(
            previous,
            para,
            styles,
            dpi,
            is_hwp3_variant,
        ));
    Some(lead.max(0))
}

/// 쪽을 연 문단의 글줄이 자기 개체 바로 아래에 있으면 그 개체의 높이. 이 글줄은 앞 문단이 아니라 쪽 위에서 잰
/// 자리다.
fn page_start_object_lead(para: &Paragraph, styles: &ResolvedStyleSet, dpi: f64) -> i32 {
    let (Some(line), Some(extent)) = (para.line_segs.first(), para_topbottom_object_extent(para))
    else {
        return 0;
    };
    let lead = line.vertical_pos
        - styles
            .para_styles
            .get(para.para_shape_id as usize)
            .map_or(0, |style| px_to_hwpunit(style.spacing_before, dpi));
    if (lead - extent).abs() <= PAGE_OPENING_TABLE_ROUNDING_HU {
        lead
    } else {
        0
    }
}

/// [`stored_object_lead`] 가운데 이 문단이 가진 개체의 몫.
///
/// 앞 문단도 자기 글줄 아래에 개체를 두면 저장 거리에 그 높이까지 들어 있다. 앞 개체를 이미 지난
/// 자리에서 더할 때는 빼야 한다.
pub(crate) fn own_object_lead(
    paragraphs: &[Paragraph],
    index: usize,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let lead =
        stored_object_lead(paragraphs, index, styles, dpi, false).filter(|&lead| lead > 0)?;
    if !hosts_para_topbottom_object(&paragraphs[index - 1]) {
        return Some(lead);
    }
    Some(lead.min(para_topbottom_object_extent(&paragraphs[index])?))
}

/// 쪽을 여는 문단의 첫 글줄 위에 통째로 놓인 자기 표나 그림의 높이(HWPUNIT). 문단 위 간격은 뺀다.
///
/// 이런 문단의 쪽 원점은 글줄이 아니라 표의 위끝이다. 편집으로 밀린 글줄의 저장 위치는 앞 문단 끝에서
/// 이어지므로 그 거리에 표 높이가 들어 있다. 쪽 원점부터 적힌 글줄은 그 위치가 곧 표 높이다.
pub(crate) fn page_opening_table_lead(
    paragraphs: &[Paragraph],
    opener: usize,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let para = paragraphs.get(opener)?;
    if let Some(lead) = shifted_picture_lead(paragraphs, opener, styles, dpi) {
        return Some(lead);
    }
    let height = para.controls.iter().find_map(|control| match control {
        Control::Table(table)
            if crate::renderer::float_placement::is_para_topbottom_float(&table.common) =>
        {
            Some(table.common.height as i32)
        }
        _ => None,
    })?;
    if para.stored_flow_shifted {
        return own_object_lead(paragraphs, opener, styles, dpi).filter(|&lead| lead >= height);
    }
    let line = para.line_segs.first()?;
    let spacing_before = styles
        .para_styles
        .get(para.para_shape_id as usize)
        .map_or(0, |style| px_to_hwpunit(style.spacing_before, dpi));
    let top = line.vertical_pos - spacing_before;
    (line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && para_topbottom_object_extent(para)
            .is_some_and(|extent| (top - extent).abs() <= PAGE_OPENING_TABLE_ROUNDING_HU))
    .then_some(top)
}

/// 편집으로 밀린 문단의 첫 글줄이 자기 그림 바로 아래에 있으면 글줄에서 문단 위 간격을 뺀 거리.
fn shifted_picture_lead(
    paragraphs: &[Paragraph],
    index: usize,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let top = shifted_picture_top(paragraphs, index)?;
    let para = &paragraphs[index];
    let gap = paragraph_boundary_gap(&paragraphs[index - 1], para, styles, dpi, false);
    Some(para.line_segs.first()?.vertical_pos - top - gap).filter(|&lead| lead > 0)
}

/// 편집으로 밀린 문단의 첫 글줄이 자기 그림 바로 아래에 있을 때 그 그림의 위끝(HWPUNIT).
///
/// 그림의 상자는 위 간격을 포함한 문단 위끝에서 시작하므로 앞 문단 끝에서 글줄까지가 그림 상자의 높이다.
pub(crate) fn shifted_picture_top(paragraphs: &[Paragraph], index: usize) -> Option<i32> {
    let para = paragraphs
        .get(index)
        .filter(|para| para.stored_flow_shifted)?;
    if !para
        .controls
        .iter()
        .all(|control| matches!(control, Control::Picture(_) | Control::Shape(_)))
    {
        return None;
    }
    let top = paragraph_flow_end(paragraphs.get(index.checked_sub(1)?)?)?;
    let distance = para.line_segs.first()?.vertical_pos.checked_sub(top)?;
    let extent = para_topbottom_object_extent(para)?;
    ((distance - extent).abs() <= PAGE_OPENING_TABLE_ROUNDING_HU).then_some(top)
}

/// 저장된 글줄 위치와 표 바깥 높이의 반올림 차이.
const PAGE_OPENING_TABLE_ROUNDING_HU: i32 = 8;

/// 문단 경계 간격(HWPUNIT) = 앞 문단 아래 간격 + 뒤 문단 위 간격.
fn paragraph_boundary_gap(
    prev: &Paragraph,
    curr: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
    is_hwp3_variant: bool,
) -> i32 {
    shape_boundary_gap(
        prev.para_shape_id,
        curr.para_shape_id,
        styles,
        dpi,
        is_hwp3_variant,
    )
}

fn shape_boundary_gap(
    prev_shape: u16,
    curr_shape: u16,
    styles: &ResolvedStyleSet,
    dpi: f64,
    is_hwp3_variant: bool,
) -> i32 {
    let style = |shape: u16| styles.para_styles.get(shape as usize);
    let spacing_before = crate::renderer::hwp3_variant_flow_spacing_before(
        style(curr_shape).map_or(0.0, |style| style.spacing_before),
        is_hwp3_variant,
    );
    px_to_hwpunit(
        style(prev_shape).map_or(0.0, |style| style.spacing_after) + spacing_before,
        dpi,
    )
}

/// 문단 기준 자리차지 개체(비-TAC, 위아래)를 가진 문단인가.
fn hosts_para_topbottom_object(para: &Paragraph) -> bool {
    para.controls.iter().any(|control| {
        let common = match control {
            Control::Table(table) => &table.common,
            Control::Picture(picture) => &picture.common,
            Control::Shape(shape) => shape.common(),
            Control::Equation(equation) => &equation.common,
            _ => return false,
        };
        crate::renderer::float_placement::is_para_topbottom_float(common)
    })
}

pub(crate) fn recalculate_section_vpos_with_start(
    paragraphs: &mut [Paragraph],
    start_para: usize,
    ignore_reset_range: Option<std::ops::Range<usize>>,
    start: SectionReflowStart,
    styles: &ResolvedStyleSet,
    dpi: f64,
    is_hwp3_variant: bool,
) {
    let start_stored_end = start.stored_end;
    if paragraphs.is_empty() || start_para >= paragraphs.len() {
        return;
    }

    // 문단 경계 gap (HWPUNIT) = 앞 문단 spacing_after + 뒤 문단 spacing_before.
    // recalculate_cell_paragraph_vpos 의 boundary_gaps 와 동일 산식.
    let boundary_gap = |prev: &Paragraph, curr: &Paragraph| -> i32 {
        paragraph_boundary_gap(prev, curr, styles, dpi, is_hwp3_variant)
    };
    // 고친 문단의 앞뒤 경계에 편집 전 저장돼 있던 간격.
    let edited_shape = start
        .previous_shape
        .unwrap_or(paragraphs[start_para].para_shape_id);
    let stored_gap_before = |prev: &Paragraph| -> i32 {
        shape_boundary_gap(
            prev.para_shape_id,
            edited_shape,
            styles,
            dpi,
            is_hwp3_variant,
        )
    };
    let stored_gap_after = |next: &Paragraph| -> i32 {
        shape_boundary_gap(
            edited_shape,
            next.para_shape_id,
            styles,
            dpi,
            is_hwp3_variant,
        )
    };

    let seg_end = paragraph_flow_end;
    let is_ignored = |pi: usize| {
        ignore_reset_range
            .as_ref()
            .is_some_and(|range| range.contains(&pi))
    };

    // 직전 문단(마지막 비어있지 않은 lineseg 보유 문단) 인덱스.
    // start_para 이전 문단들은 이 호출에서 이동하지 않으므로 현재 좌표가 곧 저장 좌표다.
    let mut prev_idx: Option<usize> = paragraphs[..start_para]
        .iter()
        .rposition(|p| !p.line_segs.is_empty());
    let mut next_vpos = match prev_idx {
        Some(pp) => seg_end(&paragraphs[pp]).unwrap_or(0),
        // 첫 문단: 기존 vpos 유지
        None => paragraphs[start_para]
            .line_segs
            .first()
            .map(|ls| ls.vertical_pos)
            .unwrap_or(0),
    };
    // 리셋 감지 기준 — 직전 문단의 "이동 전(저장)" first/end.
    let mut orig_prev_first: Option<i32> = prev_idx
        .and_then(|pp| paragraphs[pp].line_segs.first())
        .map(|ls| ls.vertical_pos);
    let mut orig_prev_end: Option<i32> = prev_idx.and_then(|pp| seg_end(&paragraphs[pp]));
    // 직전 문단이 이번 편집의 변조 대상이었는가 + 직전 문단에 적용된 delta.
    let mut prev_modified = false;
    let mut prev_delta: i32 = 0;
    // 직전 줄 보유 문단과 현재 문단 사이에 저장 줄이 없는 문단이 있었는가.
    let mut skipped_unlined = false;
    // start_para 에서 이어지는 변조 구간 안인가 — 구간 뒤 첫 원본 문단에서 false 가 된다.
    let mut in_start_run = true;
    // 저장 first 가 앞 문단 end + 스타일 gap 을 넘는 정당한 출처: 그 문단이 소유한
    // 문단 기준 자리차지 개체(비-TAC, 위아래)가 첫 글줄을 개체 아래로 민 경우다.
    // 다른 문단의 초과분(TAC 호스트 th 관례, 편집 합성 줄 따위)은 점유가 아니다.

    // 줄 위치를 적지 않는 프로그램이 만든 파일은 모든 줄이 0이다. 이때 0은 쪽 원점이 아니므로 앞 문단에
    // 잇는다. 그대로 두면 옮긴 문단 다음에서 쪽이 바뀐다.
    let unplaced_lines = start.edited && {
        let mut stored = paragraphs
            .iter()
            .enumerate()
            .filter(|(pi, para)| *pi != start_para && !is_ignored(*pi) && !para.stored_flow_shifted)
            .flat_map(|(_, para)| &para.line_segs)
            .peekable();
        stored.peek().is_some() && stored.all(|line| line.vertical_pos == 0)
    };
    // 끼운 문단은 앞 문단의 표가 끝난 자리에서 시작한다. 그 높이가 뒤 문단의 몫으로 남으면 끼운
    // 문단은 표 위에 적히고 뒤 문단은 표 높이만큼 더 내려간다.
    let host_lead = ignore_reset_range
        .as_ref()
        .filter(|range| start.edited && range.start == start_para + 1)
        .and_then(|range| paragraphs.get(range.end))
        .and_then(|successor| {
            let host = &paragraphs[start_para];
            object_lead_after_host(
                host,
                successor,
                start_stored_end.or_else(|| paragraph_flow_end(host))?,
                stored_gap_after(successor),
            )
        });
    let mut previous_empty_box = None;
    for pi in start_para..paragraphs.len() {
        let empty_box = paragraphs[pi].stored_empty_line_box();
        let shared_origin = empty_box.is_some() && empty_box == previous_empty_box;
        previous_empty_box = empty_box;
        if paragraphs[pi].line_segs.is_empty() {
            skipped_unlined = true;
            continue;
        }

        let para_modified = pi == start_para || is_ignored(pi);
        let current_start = paragraphs[pi].line_segs[0].vertical_pos;
        let is_original_lineseg =
            paragraphs[pi].line_segs[0].tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0;

        // 리셋 감지: 신규 문단(placeholder)·합성 seg 는 제외. 기준은 직전 문단의
        // "저장" 좌표여야 한다 — 직전이 편집 문단(start_para)이면 reflow 로 end 가
        // 이미 변조됐으므로 호출자가 캡처해 준 reflow 이전 저장 end 를 쓰고(성장
        // 편집의 가짜 리셋과 저장-겹침 문서의 정당한 리셋을 모두 정확히 판별),
        // 없으면 reflow 가 보존하는 first 로 보수적으로 비교한다. 신규 문단이
        // 직전이면 placeholder 라 first(=0) 기준. 미변조 경계는 end 기준을
        // 유지한다(연속 0-first 밴드 감지에 필요).
        let prev_stored_bound = if prev_idx == Some(start_para) && !is_ignored(start_para) {
            start_stored_end.or(orig_prev_first)
        } else if prev_modified {
            orig_prev_first
        } else {
            orig_prev_end
        };
        // 같은 저장 원점에 놓인 미편집 문단은 앞 문단의 이동량을 함께 받는다.
        // 쪽 맨 위가 반복되는 0 원점과 명시적 단·쪽 경계는 독립적으로 유지한다.
        let is_reset = is_original_lineseg
            && (!shared_origin || prev_modified || para_modified)
            && !is_ignored(pi)
            && !unplaced_lines
            && prev_stored_bound.is_some_and(|bound| current_start < bound);
        // 사용자가 넣은 쪽 나눔은 늘 새 쪽에서 시작하므로 앞 문단이 밀려도 옮기지 않는다. 앞 문단이
        // 새로 끼운 문단이면 저장 좌표만으로는 되돌아간 자리인지 알 수 없다.
        let is_reset = is_reset
            || (start.edited
                && is_original_lineseg
                && !para_modified
                && paragraphs[pi].starts_user_page());

        // [#9620] 편집한 문단의 저장 첫 줄이 앞 자리차지 표의 바깥 상자 끝이면
        // 그 끝이 글줄 원점을 소유한다. 표 호스트의 줄 전진량만으로 다시 이으면
        // 개체가 이미 소비한 높이를 잃고 글줄이 표 안으로 올라간다.
        let follows_stored_float = pi == start_para
            && !is_ignored(pi)
            && prev_idx.is_some_and(|owner| {
                use crate::renderer::float_placement::{
                    is_para_topbottom_float, para_relative_float_table_host,
                    stored_float_successor_at_box_end,
                };

                let host = &paragraphs[owner];
                owner + 1 == pi
                    && para_relative_float_table_host(host)
                    && host.controls.iter().any(|control| {
                        matches!(control, Control::Table(table)
                            if is_para_topbottom_float(&table.common)
                                && table.common.flow_with_text
                                && matches!(table.common.vert_align, crate::model::shape::VertAlign::Top)
                                && stored_float_successor_at_box_end(host, table, &paragraphs[pi]))
                    })
            });
        let retained_start =
            pi == start_para && !is_ignored(pi) && start.retained_origin == Some(current_start);
        // 고친 문단의 글줄이 자기 자리차지 개체 아래에 저장돼 있으면 앞 문단 끝에 다시 잇지 않는다.
        let below_own_object = pi == start_para
            && !is_ignored(pi)
            && (start_stored_end.is_some() || start.edited)
            && !paragraphs[pi].layout_float_band
            && hosts_para_topbottom_object(&paragraphs[pi])
            && prev_idx.is_some_and(|owner| {
                current_start > next_vpos.saturating_add(stored_gap_before(&paragraphs[owner]))
            });
        // 이어 붙이거나 쪽을 나눠 개체와 글줄을 함께 받은 문단은 글줄이 개체 아래로 간다.
        let merged_lead = start
            .split_lead
            .filter(|_| pi == start_para && hosts_para_topbottom_object(&paragraphs[pi]));
        let delta = if is_reset || follows_stored_float || retained_start {
            // 단/쪽 리셋 또는 편집한 글줄의 표 끝 원점은 저장 좌표를 유지한다.
            merged_lead.unwrap_or(0)
        } else if below_own_object {
            // 위 간격을 바꿨으면 개체와 글줄이 함께 그만큼 움직인다.
            prev_idx.map_or(0, |owner| {
                boundary_gap(&paragraphs[owner], &paragraphs[pi])
                    - stored_gap_before(&paragraphs[owner])
            })
        } else if skipped_unlined && !para_modified {
            // 저장 줄 없는 문단의 높이는 조판이 그때 정하고, 그 자리는 이 문단의 저장
            // 좌표에만 남아 있다. 앞 문단 end 의 이동만 옮겨 그 간격을 지킨다.
            let stored_prev_end = if prev_idx == Some(start_para) && !is_ignored(start_para) {
                start_stored_end.or(orig_prev_end)
            } else {
                orig_prev_end
            };
            stored_prev_end.map_or(0, |end| next_vpos - end)
        } else if para_modified || prev_modified || unplaced_lines {
            // 변조 인접 경계 — 이동 후 흐름에 스타일 여백 gap 으로 다시 잇는다.
            let gap = prev_idx
                .map(|pp| boundary_gap(&paragraphs[pp], &paragraphs[pi]))
                .unwrap_or(0);
            // [#8440] 변조 구간 바로 뒤 원본 문단: 편집 전 저장 경계에서 스타일 gap 을
            // 넘는 점유(자리차지 개체 높이)를 보존한다.
            let occupied = match start_stored_end {
                _ if merged_lead.is_some() => merged_lead.unwrap_or(0),
                _ if pi == start_para + 1 && is_ignored(pi) => {
                    start.split_lead.or(host_lead).unwrap_or(0)
                }
                _ if !para_modified && in_start_run && start.successor_lead.is_some() => start
                    .successor_lead
                    .unwrap_or(0)
                    .saturating_sub(host_lead.unwrap_or(0))
                    .max(0),
                Some(stored_end)
                    if !para_modified
                        && in_start_run
                        && is_original_lineseg
                        && !is_ignored(start_para)
                        && hosts_para_topbottom_object(&paragraphs[pi])
                        && current_start < stored_end =>
                {
                    page_start_object_lead(&paragraphs[pi], styles, dpi)
                }
                Some(stored_end)
                    if !para_modified
                        && in_start_run
                        && is_original_lineseg
                        && !is_ignored(start_para)
                        && hosts_para_topbottom_object(&paragraphs[pi]) =>
                {
                    let stored_gap = stored_gap_after(&paragraphs[pi]);
                    current_start
                        .saturating_sub(stored_end)
                        .saturating_sub(stored_gap)
                        .saturating_sub(host_lead.unwrap_or(0))
                        .max(0)
                }
                // 띠를 다시 낸 편집은 호출자가 띠의 마지막 문단이 끝나던 자리를 준다.
                Some(band_end)
                    if !para_modified
                        && in_start_run
                        && is_original_lineseg
                        && is_ignored(start_para)
                        && paragraphs[start_para].layout_float_band
                        && hosts_para_topbottom_object(&paragraphs[pi]) =>
                {
                    current_start
                        .saturating_sub(band_end)
                        .saturating_sub(gap)
                        .max(0)
                }
                // 띠가 낸 줄은 자기 개체가 첫 줄 앞에 비운 거리를 가진다. 앞 문단 끝에 이어도 지킨다.
                _ if !para_modified => {
                    crate::renderer::float_placement::own_object_lead(&paragraphs[pi], styles, dpi)
                }
                _ => 0,
            };
            // A newly projected block-picture band starts at its own local
            // origin. Its first row already includes the reserved lead.
            let band_lead = if pi == start_para
                && is_ignored(pi)
                && prev_idx.is_some()
                && paragraphs[pi].layout_float_band
                && hosts_para_topbottom_object(&paragraphs[pi])
            {
                current_start.max(0)
            } else {
                0
            };
            // 고친 문단이 자리차지 개체를 소유하면 다음 문단은 글줄 끝이 아니라 개체 아래에
            // 저장돼 있다. 글줄 끝에 다시 이으면 개체 높이를 잃고 개체와 겹친다.
            let below_own_float = (pi == start_para + 1
                && prev_idx == Some(start_para)
                && !para_modified
                && is_original_lineseg
                && !is_ignored(start_para))
            .then(|| {
                next_vpos_below_own_float(
                    &paragraphs[start_para],
                    &paragraphs[pi],
                    start_stored_end?,
                    next_vpos,
                    gap,
                    stored_gap_after(&paragraphs[pi]),
                    hosts_para_topbottom_object(&paragraphs[start_para]),
                    || section_body_height(&paragraphs[..=start_para]),
                )
            })
            .flatten();
            below_own_float.unwrap_or_else(|| {
                next_vpos
                    .saturating_add(gap)
                    .saturating_add(occupied)
                    .saturating_add(band_lead)
            }) - current_start
        } else {
            // 미변조 연속 경계 — 직전 delta 캐리로 기존 간격을 정확히 보존.
            prev_delta
        };
        // 앞 표가 쪽을 넘겨 나뉘었으면 이 문단은 표의 나머지 높이 아래에 저장돼 있다. 표가 밀리면
        // 다음 쪽으로 넘어가는 나머지도 그만큼 늘므로 쪽이 바뀌어도 옮김을 잇는다.
        let delta = if start.edited
            && is_reset
            && !prev_modified
            && prev_idx.is_some_and(|host| {
                // 앞선 편집에서 표를 따라 이미 옮긴 문단이면, 옮긴 뒤의 표 자리로는 첫 조각이 원래
                // 쪽 안에 있었는지 다시 셀 수 없다.
                let host_top = (!paragraphs[pi].stored_flow_shifted)
                    .then(|| paragraphs[host].line_segs.first())
                    .flatten()
                    .map(|line| i64::from(line.vertical_pos) - i64::from(prev_delta));
                host + 1 == pi
                    && starts_below_split_table(
                        &paragraphs[host],
                        host_top.zip(section_body_height(&paragraphs[..=host])),
                        current_start,
                    )
            })
            && current_start.saturating_add(prev_delta) > 0
        {
            prev_delta
        } else {
            delta
        };

        // 같은 띠 안에서 함께 낸 문단들은 서로의 간격까지 정해져 있다. 앞 문단 끝에 다시 이으면
        // 개체 아래로 내려간 다음 문단이 개체 자리로 올라간다.
        let same_band = pi > start_para
            && is_ignored(pi)
            && prev_idx == Some(pi - 1)
            && paragraphs[pi].layout_float_band
            && paragraphs[pi - 1].layout_float_band
            && orig_prev_end.is_some_and(|end| current_start >= end);
        let delta = if same_band { prev_delta } else { delta };

        // 다음 문단의 리셋 감지 기준은 "이동 전(저장)" first/end 로 기록한다.
        let orig_first = current_start;
        let orig_end = seg_end(&paragraphs[pi]);

        let mut tail_delta = delta;
        if delta != 0 {
            // Preserve the fact that this stored paragraph moved during an edit.
            // Saving can then publish a new page origin from actual pagination.
            // 나눈 문단이 가져간 글자처럼 취급한 개체의 줄도 앞 문단에 이어 매긴 값이라 같은 표시를 남긴다.
            // 표시가 없으면 개체가 쪽 아래로 넘쳐도 저장된 자리로 보고 앞 쪽에 둔다.
            // 자리차지 개체를 가져간 글줄은 개체가 다음 쪽으로 넘어가거나 돌아올 때 다시 이어야 하므로 표시를 남긴다.
            let carries_object = (is_ignored(pi) || merged_lead.is_some())
                && !paragraphs[pi].controls.is_empty()
                && (para_topbottom_object_extent(&paragraphs[pi]).is_none()
                    || start.split_lead.is_some());
            if start.edited && is_original_lineseg && (!para_modified || carries_object) {
                paragraphs[pi].stored_flow_shifted = true;
            }
            let mut saved_line_end = None;
            let text_only = paragraphs[pi].controls.is_empty();
            for seg in &mut paragraphs[pi].line_segs {
                // [#9593] 바뀌지 않은 문단이 여러 쪽에 걸치면 첫 쪽의 이동량만
                // 전달한다. 다음 저장 쪽의 줄과 그 뒤 문단은 별도 원점을 쓴다.
                if !para_modified
                    && is_original_lineseg
                    && seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    && saved_line_end.is_some_and(|end| seg.vertical_pos < end)
                {
                    tail_delta = 0;
                    break;
                }
                saved_line_end = Some(
                    seg.vertical_pos
                        .saturating_add(line_flow_advance_hu(seg, text_only)),
                );
                seg.vertical_pos = seg.vertical_pos.saturating_add(delta);
            }
        }

        // 다음 문단의 시작 vpos 계산 (이동 후 end = 저장 end + delta)
        if let Some(end) = orig_end {
            next_vpos = end.saturating_add(tail_delta);
        }
        // 새로 끼운 빈 호스트의 줄은 자리차지 개체 옆이 아니라 개체 윗변에 놓인다. 다음 문단은
        // 줄 끝이 아니라 개체 바깥 상자 끝에서 이어야 화면의 자리와 저장 좌표가 같다.
        // 나눈 그림 문단은 쪽을 나눈 뒤 그림이 놓인 쪽을 보고 정하므로 글줄에 잇는다.
        let split_host = start.split_lead.is_some() && is_ignored(pi);
        if (is_ignored(pi) || unplaced_lines)
            && !split_host
            && paragraphs[pi].text.trim().is_empty()
        {
            if let Some(object_end) = para_topbottom_object_extent(&paragraphs[pi]).map(|extent| {
                paragraphs[pi].line_segs[0]
                    .vertical_pos
                    .saturating_add(extent)
            }) {
                next_vpos = next_vpos.max(object_end);
            }
        }
        orig_prev_first = Some(orig_first);
        orig_prev_end = orig_end;
        prev_modified = para_modified;
        prev_delta = tail_delta;
        prev_idx = Some(pi);
        skipped_unlined = false;
        if !para_modified {
            in_start_run = false;
            // The stored end and flow end now agree. Every following
            // untouched paragraph will also carry a zero delta, including
            // across unlined paragraphs and stored resets.
            if tail_delta == 0
                && ignore_reset_range
                    .as_ref()
                    .is_none_or(|range| pi + 1 >= range.end)
            {
                break;
            }
        }
    }
}

/// 문단들 가운데 마지막 구역 정의가 정한 본문 높이.
pub(crate) fn section_body_height(paragraphs: &[Paragraph]) -> Option<i32> {
    paragraphs
        .iter()
        .rev()
        .flat_map(|para| para.controls.iter().rev())
        .find_map(|control| match control {
            Control::SectionDef(section) => {
                let body =
                    crate::model::page::PageAreas::from_page_def(&section.page_def).body_area;
                Some(body.bottom.saturating_sub(body.top))
            }
            _ => None,
        })
}

/// 저장 줄이 없는 문단 뒤에 놓인 문단의 첫 줄 자리(본문 누적축). 줄이 있는 가장 가까운 앞
/// 문단의 끝에서 시작해 그 뒤 문단들의 높이와 문단 사이 간격을 더한다. 바로 앞 문단에 줄이
/// 있으면 기존 이음이 그 자리를 알므로 `None`이다. 높이를 글줄만으로 정할 수 없는 개체 문단이
/// 끼어 있어도 `None`이다.
pub(crate) fn first_row_origin_after_unlined(
    paragraphs: &[Paragraph],
    index: usize,
    column_width_px: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
    is_hwp3_variant: bool,
) -> Option<i32> {
    let breaks = |para: &Paragraph| {
        matches!(
            para.column_type,
            ColumnBreakType::Section | ColumnBreakType::Page | ColumnBreakType::Column
        ) || styles
            .para_styles
            .get(para.para_shape_id as usize)
            .is_some_and(|style| style.page_break_before)
    };
    if !paragraphs[index.checked_sub(1)?].line_segs.is_empty() && !breaks(&paragraphs[index]) {
        return None;
    }
    let lined = paragraphs[..index]
        .iter()
        .rposition(|para| !para.line_segs.is_empty());
    // 쪽이나 단을 새로 여는 문단부터는 그 쪽 맨 위가 0이다.
    let opening = paragraphs[..=index].iter().rposition(breaks);
    let spacing = |para: &Paragraph| {
        styles
            .para_styles
            .get(para.para_shape_id as usize)
            .map_or((0.0, 0.0), |style| {
                (
                    crate::renderer::hwp3_variant_flow_spacing_before(
                        style.spacing_before,
                        is_hwp3_variant,
                    ),
                    style.spacing_after,
                )
            })
    };
    let first = lined.map_or(0, |at| at + 1);
    let opening = opening.filter(|at| *at >= first);
    let first = opening.unwrap_or(first);
    // 다단이 바뀌는 자리는 앞 단들의 높이에 달려 있어 글줄만으로 알 수 없다.
    if paragraphs[first..=index]
        .iter()
        .any(|para| para.column_type == ColumnBreakType::MultiColumn)
    {
        return None;
    }
    let mut end = match (opening, lined) {
        (None, Some(at)) => paragraph_flow_end(&paragraphs[at])?,
        _ => 0,
    };
    for at in first..=index {
        let above = at
            .checked_sub(1)
            .filter(|_| opening != Some(at))
            .map_or(0.0, |previous| spacing(&paragraphs[previous]).1);
        if at > 0 {
            let gap = above + spacing(&paragraphs[at]).0;
            end = end.saturating_add(px_to_hwpunit(gap, dpi));
        }
        if at == index {
            break;
        }
        let para = &paragraphs[at];
        if para.controls.iter().any(|control| {
            matches!(
                control,
                Control::Table(_) | Control::Picture(_) | Control::Shape(_) | Control::Equation(_)
            )
        }) {
            return None;
        }
        let mut measured = para.clone();
        reflow_line_segs(
            &mut measured,
            ParagraphBox::body_for_style(
                column_width_px,
                styles.para_styles.get(para.para_shape_id as usize),
                dpi,
            ),
            styles,
            dpi,
        );
        let height =
            paragraph_flow_end(&measured)?.saturating_sub(measured.line_segs.first()?.vertical_pos);
        end = end.saturating_add(height);
    }
    Some(end)
}

/// 자리차지 개체를 소유한 문단을 고쳤을 때, 개체 아래에 저장된 다음 문단의 새 시작 vpos.
///
/// 다음 문단이 표의 바깥 상자 끝에 정확히 저장돼 있으면 표 위에 들어가는 글줄은 다음 문단을
/// 옮기지 않고, 표에 걸리는 글줄부터 표 아래로 내려가 그만큼 민다. 그 밖의 개체는 편집 전
/// 간격을 그대로 지킨다. 개체 아래에 저장돼 있지 않으면 `None`이다.
/// 글줄이 표 아래로 내려가 다음 문단이 본문 끝을 넘으면 다음 문단은 다음 쪽에서 시작한다. 이 쪽의
/// 표 높이를 더한 자리에 두면 한 쪽을 더 건너뛰므로 `None`을 돌려준다.
fn next_vpos_below_own_float(
    host: &Paragraph,
    next: &Paragraph,
    stored_end: i32,
    host_end: i32,
    gap: i32,
    stored_gap: i32,
    owns_float: bool,
    body_height: impl FnOnce() -> Option<i32>,
) -> Option<i32> {
    use crate::renderer::float_placement::{
        is_para_topbottom_float, stored_float_successor_at_box_end,
    };
    let next_line = next.line_segs.first()?;
    let next_start = next_line.vertical_pos;
    if !owns_float || next_start <= stored_end.saturating_add(stored_gap) {
        return None;
    }
    let table = host.controls.iter().find_map(|control| match control {
        Control::Table(table)
            if is_para_topbottom_float(&table.common)
                && matches!(table.common.vert_align, crate::model::shape::VertAlign::Top)
                && stored_float_successor_at_box_end(host, table, next) =>
        {
            Some(table)
        }
        _ => None,
    });
    let Some(table) = table else {
        return Some(
            host_end
                .saturating_add(next_start - stored_end)
                .saturating_add(gap - stored_gap),
        );
    };
    let first = host.line_segs.first()?.vertical_pos;
    // 글 없는 문단의 줄은 표에 밀리지 않는다. 아래 간격은 그 줄에서 재므로 표보다 길 때만 다음 문단을 민다.
    if let ([line], true) = (host.line_segs.as_slice(), host.text.trim().is_empty()) {
        let below_line = first.saturating_add(line.line_height).saturating_add(gap);
        return Some(next_start.max(below_line));
    }
    let table_top = first.saturating_add(table.common.vertical_offset as i32);
    let text_only = host.controls.is_empty();
    let mut pushed = false;
    let mut end = first;
    for line in &host.line_segs {
        if !pushed && end.saturating_add(line.line_height) > table_top {
            pushed = true;
            end = next_start;
        }
        end = end.saturating_add(line_flow_advance_hu(line, text_only));
    }
    let after_text = end.saturating_add(gap);
    let next_end = after_text.saturating_add(next_line.line_height);
    if pushed && body_height().is_some_and(|height| next_end > height) {
        return None;
    }
    // 글줄이 줄어 다음 문단까지 표 위에 들어가면 글줄 끝에 잇는다.
    let fits_above = next_end <= table_top;
    Some(if pushed || fits_above {
        after_text
    } else {
        next_start
    })
}

/// [Task #2299] 문단의 흐름 end (마지막 LineSeg 의 vpos + 전진량, TAC th-관례).
/// 편집 호출자가 reflow 이전에 캡처해 `recalculate_section_vpos` 의
/// `start_stored_end` 로 전달하기 위한 헬퍼 — reflow 가 end 를 덮은 뒤에는 저장
/// 좌표를 복원할 수 없다.
pub(crate) fn paragraph_flow_end(para: &Paragraph) -> Option<i32> {
    para.line_segs.last().map(|ls| {
        ls.vertical_pos
            .saturating_add(line_flow_advance_hu(ls, para.controls.is_empty()))
    })
}

/// 로드와 편집의 문단 간 전진. TAC 줄은 lh에 개체 높이가 들어가면 기존 th를 쓴다.
/// 합성 일반 글자 줄은 위아래 테두리까지 이미 센 텍스트 점유를 한 번만 전진한다.
pub(crate) fn line_flow_advance_hu(seg: &LineSeg, text_only: bool) -> i32 {
    let composed_text = text_only && seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0;
    let height = if seg.text_height > 0 && (seg.line_height > seg.text_height || composed_text) {
        seg.text_height
    } else {
        seg.line_height
    };
    height.saturating_add(seg.line_spacing)
}

/// font_size(px)를 LineSeg의 line_height(HWPUNIT)로 변환한다.
/// HWP의 LineSeg.line_height = 폰트 크기 (HWPUNIT).
/// 실증 데이터: 10pt → lh=1000, 12pt → lh=1200, 25pt → lh=2500
fn font_size_to_line_height(font_size_px: f64, dpi: f64) -> i32 {
    // Round, don't truncate. `px_to_hwpunit` is `(px * 7200 / dpi) as i32`,
    // which floors toward zero, and the px it is handed came from a HWPUNIT
    // font size in the first place — so the round trip loses a unit whenever
    // the division is inexact. Measured over 1,133,228 admitted rows, that
    // truncation is 5,012 of the 5,215 `line_height` disagreements against
    // HWP's stored records, every one of them exactly -1.
    round_px_to_hwpunit(font_size_px, dpi)
}

/// `px_to_hwpunit` with round-half-away-from-zero instead of truncation.
fn round_px_to_hwpunit(px: f64, dpi: f64) -> i32 {
    (px * 7_200.0 / dpi).round() as i32
}

/// ParaPr의 줄간격 설정으로부터 LineSeg.line_spacing(HWPUNIT)을 계산한다.
///
/// line_spacing = 현재 줄 하단 → 다음 줄 상단 사이의 추가 간격.
/// Y advance = line_height + line_spacing.
fn compute_line_spacing_hwp(
    ls_type: LineSpacingType,
    ls_value: f64,
    line_height_hwp: i32,
    dpi: f64,
) -> i32 {
    match ls_type {
        LineSpacingType::Percent => {
            // ls_value = 비율값 (예: 160 = 160%)
            // 전체 줄 피치 = line_height * percent / 100
            // line_spacing = 전체 줄 피치 - line_height
            // [#2279] sub-100% 퍼센트는 음수 gap(압축)으로 존중 — 한글은
            // line=60% 를 advance 13.6px(=lh×0.6)로 렌더한다 (36398700 pi20
            // 한글 재저장 anchor 1020HU 실측). 종전 .max(0) 클램프는 fresh
            // 합성을 lh 그대로(+9px/문단) 팽창시켰다.
            // **0% 는 한컴이 실제로 쓰는 값이다.** `secPr`·`colPr`·`pageNum`
            // 만 든 구역정의 첫 문단에 `PERCENT 0` 을 주어 advance 0(높이 없음)으로 만든다.
            // 한글 저장본도 `spacing = -vertsize` 로 같은 값을 적는다(실측 26/26 일치,
            // 본 문서 paraPr 43: vertsize 1500 · spacing −1500 · 다음 문단 vertpos 0).
            // 종전 `> 0.0` 가드가 이를 결손으로 보고 0 으로 깎아 **재조판 시 본문이 20px
            // 내려갔다**(원본 130.8 ↔ 재조판 150.8px, 변형 4종으로 잔차 0.000 확인).
            // 결손 판정은 음수로 좁힌다 — 미지정 0 은 파서에서 160% 로 채운다.
            if ls_value >= 0.0 {
                // 한컴은 퍼센트 줄간격을 **4 HWPUNIT 배수로** 반올림한다(half away from zero).
                // 165%×1400 → 910 이 아니라 912, 145%×600 → 272, 145%×500 → 224.
                // 코퍼스 101,321줄(개체 없는 문단): 현재식 75.2% ↔ 4배수 스냅 98.9% 일치.
                // 160·140·130·100·200% 는 원래 4 배수라 무변화 — 바뀌는 것은 145·165·105·110·115% 계열뿐.
                let raw = line_height_hwp as f64 * (ls_value - 100.0) / 100.0;
                ((raw.abs() / 4.0 + 0.5).floor() * 4.0 * raw.signum()) as i32
            } else {
                0
            }
        }
        LineSpacingType::Fixed => {
            // ls_value = 고정 줄 피치 (px, resolver가 HWPUNIT→px 변환 완료)
            // line_spacing = 고정값 - line_height
            let fixed_hwp = round_px_to_hwpunit(ls_value, dpi);
            (fixed_hwp - line_height_hwp).max(0)
        }
        LineSpacingType::SpaceOnly => {
            // ls_value = 줄 사이 추가 간격만 (px)
            round_px_to_hwpunit(ls_value, dpi)
        }
        LineSpacingType::Minimum => {
            // 최소값: 콘텐츠가 최소값보다 크면 추가 간격 없음
            let min_hwp = round_px_to_hwpunit(ls_value, dpi);
            (min_hwp - line_height_hwp).max(0)
        }
    }
}

#[cfg(test)]
mod fill_cursor_tests {
    use super::*;

    fn collect_one_interval_at_a_time(
        tokens: &[BreakToken],
        text_chars: &[char],
        available_width_px: f64,
        indent_px: f64,
        default_tab_width: f64,
        korean_break_unit: u8,
        condense_min_space: u8,
        initial_start_idx: usize,
        initial_is_first_line: bool,
    ) -> Vec<LineBreakResult> {
        let mut cursor = FillCursor::new(initial_start_idx, initial_is_first_line);
        let mut results = Vec::new();
        while let Some(result) = fill_one_interval(
            tokens,
            text_chars,
            available_width_px,
            indent_px,
            TabFill::default_only(default_tab_width),
            korean_break_unit,
            condense_min_space,
            &[],
            &[],
            &mut cursor,
            None,
        ) {
            results.push(result.line);
        }
        results
    }

    fn assert_cursor_matches_frozen_scalar(
        tokens: &[BreakToken],
        text_chars: &[char],
        available_width_px: f64,
        indent_px: f64,
        default_tab_width: f64,
        korean_break_unit: u8,
        condense_min_space: u8,
        initial_start_idx: usize,
        initial_is_first_line: bool,
    ) -> Vec<LineBreakResult> {
        let frozen = fill_lines_before_cursor(
            tokens,
            text_chars,
            available_width_px,
            indent_px,
            default_tab_width,
            korean_break_unit,
            condense_min_space,
            initial_start_idx,
            initial_is_first_line,
        );
        let scalar = fill_lines(
            tokens,
            text_chars,
            available_width_px,
            indent_px,
            TabFill::default_only(default_tab_width),
            korean_break_unit,
            condense_min_space,
            &[],
            initial_start_idx,
            initial_is_first_line,
            true,
            None,
        );
        let resumed = collect_one_interval_at_a_time(
            tokens,
            text_chars,
            available_width_px,
            indent_px,
            default_tab_width,
            korean_break_unit,
            condense_min_space,
            initial_start_idx,
            initial_is_first_line,
        );

        assert_eq!(scalar, frozen);
        assert_eq!(resumed, frozen);
        frozen
    }

    fn assert_overflowing_object_space_moves_with_its_visible_object() {
        let chars = ['a', ' ', 'b'];
        let text = |start_idx, end_idx| BreakToken::Text {
            start_idx,
            end_idx,
            base_width: 10.0,
            width: 10.0,
            max_font_size: 12.0,
            base_char_widths: vec![10.0],
            char_widths: vec![10.0],
        };
        let tokens = [
            text(0, 1),
            BreakToken::Space {
                idx: 1,
                width: 20.0,
                condense_base: 20.0,
                max_font_size: 12.0,
                inline_width: 20.0,
            },
            text(2, 3),
        ];
        let lines = collect_one_interval_at_a_time(&tokens, &chars, 25.0, 0.0, 48.0, 0, 0, 0, true);
        assert_eq!(
            lines
                .iter()
                .map(|l| (l.start_idx, l.end_idx))
                .collect::<Vec<_>>(),
            vec![(0, 1), (1, 2), (2, 3)]
        );

        // [#7840] 반례: 개체(12)는 상자(25)에 들고 넘치는 것은 뒤 공백(8)뿐이다. 공백은
        // 줄 끝에 걸고 개체는 이 줄에 남는다.
        let tokens = [
            text(0, 1),
            BreakToken::Space {
                idx: 1,
                width: 20.0,
                condense_base: 8.0,
                max_font_size: 12.0,
                inline_width: 12.0,
            },
            text(2, 3),
        ];
        let lines = collect_one_interval_at_a_time(&tokens, &chars, 25.0, 0.0, 48.0, 0, 0, 0, true);
        assert_eq!(
            lines
                .iter()
                .map(|l| (l.start_idx, l.end_idx))
                .collect::<Vec<_>>(),
            vec![(0, 2), (2, 3)]
        );
    }

    #[test]
    fn cursor_resumes_a_long_text_token_at_each_interval() {
        let text_chars = "abcdefghij".chars().collect::<Vec<_>>();
        let tokens = vec![BreakToken::Text {
            start_idx: 0,
            end_idx: text_chars.len(),
            base_width: 100.0,
            width: 100.0,
            max_font_size: 12.0,
            base_char_widths: vec![10.0; text_chars.len()],
            char_widths: vec![10.0; text_chars.len()],
        }];

        let results = assert_cursor_matches_frozen_scalar(
            &tokens,
            &text_chars,
            25.0,
            0.0,
            48.0,
            0,
            0,
            0,
            true,
        );

        assert_eq!(
            results
                .iter()
                .map(|result| (result.start_idx, result.end_idx, result.has_line_break))
                .collect::<Vec<_>>(),
            vec![
                (0, 2, false),
                (2, 4, false),
                (4, 6, false),
                (6, 8, false),
                (8, 10, false),
            ]
        );
    }

    #[test]
    fn cursor_preserves_scalar_space_tab_and_forced_break_results() {
        // Exercise both ownership cases in the existing space-boundary contract:
        // an overflowing blank can hang, but a visible inline object cannot.
        assert_overflowing_object_space_moves_with_its_visible_object();
        let text_chars = "ab c\td\nxy".chars().collect::<Vec<_>>();
        let tokens = vec![
            BreakToken::Text {
                start_idx: 0,
                end_idx: 2,
                base_width: 20.0,
                width: 20.0,
                max_font_size: 12.0,
                base_char_widths: vec![10.0, 10.0],
                char_widths: vec![10.0, 10.0],
            },
            BreakToken::Space {
                idx: 2,
                width: 5.0,
                condense_base: 5.0,
                max_font_size: 12.0,
                inline_width: 0.0,
            },
            BreakToken::Text {
                start_idx: 3,
                end_idx: 4,
                base_width: 10.0,
                width: 10.0,
                max_font_size: 12.0,
                base_char_widths: vec![10.0],
                char_widths: vec![10.0],
            },
            BreakToken::Tab {
                idx: 4,
                max_font_size: 12.0,
                auto_left_target: None,
            },
            BreakToken::Text {
                start_idx: 5,
                end_idx: 6,
                base_width: 10.0,
                width: 10.0,
                max_font_size: 12.0,
                base_char_widths: vec![10.0],
                char_widths: vec![10.0],
            },
            BreakToken::LineBreak { idx: 6 },
            BreakToken::Text {
                start_idx: 7,
                end_idx: 9,
                base_width: 20.0,
                width: 20.0,
                max_font_size: 12.0,
                base_char_widths: vec![10.0, 10.0],
                char_widths: vec![10.0, 10.0],
            },
        ];

        let actual =
            collect_one_interval_at_a_time(&tokens, &text_chars, 24.0, 0.0, 48.0, 0, 0, 0, true);
        assert_eq!(
            actual
                .iter()
                .map(|l| (l.start_idx, l.end_idx, l.has_line_break))
                .collect::<Vec<_>>(),
            vec![
                (0, 3, false),
                (3, 4, false),
                (4, 5, false),
                (5, 7, true),
                (7, 9, false)
            ]
        );
        let before = fill_lines_before_cursor(&tokens, &text_chars, 24.0, 0.0, 48.0, 0, 0, 0, true);
        assert_ne!(
            actual, before,
            "the frozen filler deferred the overflowing space"
        );
    }
}

#[cfg(test)]
mod frame_reflow_tests {
    use super::*;
    use crate::renderer::layout_frame::{FrameExclusion, FrameExclusionPolicy};
    use crate::renderer::style_resolver::{ResolvedCharStyle, ResolvedParaStyle};

    fn styles(font_sizes: &[f64]) -> ResolvedStyleSet {
        ResolvedStyleSet {
            char_styles: font_sizes
                .iter()
                .map(|font_size| ResolvedCharStyle {
                    font_size: *font_size,
                    ratio: 1.0,
                    ..Default::default()
                })
                .collect(),
            para_styles: vec![ResolvedParaStyle::default()],
            ..Default::default()
        }
    }

    fn paragraph(text: &str, char_shapes: Vec<CharShapeRef>) -> Paragraph {
        Paragraph {
            text: text.to_string(),
            char_offsets: text
                .chars()
                .scan(0u32, |offset, character| {
                    let current = *offset;
                    *offset += character.len_utf16() as u32;
                    Some(current)
                })
                .collect(),
            char_count: text.encode_utf16().count() as u32 + 1,
            char_shapes,
            ..Default::default()
        }
    }

    fn shared_metrics(lines: &[LineSeg]) -> Vec<(i32, i32, i32, i32, i32)> {
        lines
            .iter()
            .map(|line| {
                (
                    line.vertical_pos,
                    line.line_height,
                    line.text_height,
                    line.baseline_distance,
                    line.line_spacing,
                )
            })
            .collect()
    }

    fn line_fields(lines: &[LineSeg]) -> Vec<(u32, i32, i32, i32, i32, i32, i32, i32, u32)> {
        lines
            .iter()
            .map(|line| {
                (
                    line.text_start,
                    line.vertical_pos,
                    line.line_height,
                    line.text_height,
                    line.baseline_distance,
                    line.line_spacing,
                    line.column_start,
                    line.segment_width,
                    line.tag,
                )
            })
            .collect()
    }

    fn frozen_scalar_projection(
        para: &Paragraph,
        available_width_px: f64,
        styles: &ResolvedStyleSet,
        dpi: f64,
    ) -> Vec<LineSeg> {
        let text_chars = para.text.chars().collect::<Vec<_>>();
        let style = styles.para_styles.get(para.para_shape_id as usize);
        let indent_px = style.map(|value| value.indent).unwrap_or(0.0);
        let english_break_unit = style.map(|value| value.english_break_unit).unwrap_or(0);
        let korean_break_unit = style.map(|value| value.korean_break_unit).unwrap_or(0);
        let condense_min_space = style.map(|value| value.condense_min_space).unwrap_or(0);
        let default_tab_width = style.map(|value| value.default_tab_width).unwrap_or(0.0);
        let line_spacing_type = style
            .map(|value| value.line_spacing_type)
            .unwrap_or(LineSpacingType::Percent);
        let line_spacing_value = style.map(|value| value.line_spacing).unwrap_or(160.0);
        let tokens = tokenize_paragraph_with_regenerated_space_metric(
            &text_chars,
            &para.char_offsets,
            &para.char_shapes,
            styles,
            english_break_unit,
            korean_break_unit,
            SpaceMetric::Stored,
            &[],
            para.control_mask & (1 << 0x18) != 0,
            SourceScalars::of(para),
        );
        let line_breaks = fill_lines_before_cursor(
            &tokens,
            &text_chars,
            available_width_px,
            indent_px,
            default_tab_width,
            korean_break_unit,
            condense_min_space,
            0,
            true,
        );
        let segment_width = px_to_hwpunit(available_width_px, dpi);
        let source_tag = para
            .line_segs
            .first()
            .map(|line| line.tag)
            .unwrap_or(LineSeg::TAG_SINGLE_SEGMENT_LINE | LineSeg::TAG_IMPLEMENTATION_PROPERTY);
        let mut vertical_pos = para
            .line_segs
            .first()
            .map(|line| line.vertical_pos)
            .unwrap_or(0);

        line_breaks
            .iter()
            .enumerate()
            .map(|(index, line)| {
                let font_size = if line.max_font_size > 0.0 {
                    line.max_font_size
                } else {
                    12.0
                };
                let line_height = font_size_to_line_height(font_size, dpi);
                let line_spacing = compute_line_spacing_hwp(
                    line_spacing_type,
                    line_spacing_value,
                    line_height,
                    dpi,
                );
                let projected = LineSeg {
                    text_start: if index == 0 {
                        0
                    } else {
                        char_index_to_utf16_offset(para, line.start_idx)
                    },
                    vertical_pos,
                    line_height,
                    text_height: line_height,
                    baseline_distance: baseline_distance_hwp(line_height),
                    line_spacing,
                    column_start: 0,
                    segment_width,
                    tag: if source_tag == 0 {
                        LineSeg::TAG_SINGLE_SEGMENT_LINE
                    } else {
                        source_tag
                    },
                };
                vertical_pos += line_height + line_spacing;
                projected
            })
            .collect()
    }

    #[test]
    fn frame_reflow_projects_two_intervals_as_one_physical_row() {
        let styles = styles(&[12.0]);
        let para = paragraph(
            "abcdef ghijkl",
            vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
        );
        let mut frame = LayoutFrame::new(
            0..9_000,
            100,
            vec![FrameExclusion {
                horizontal: 3_000..5_000,
                vertical: 0..10_000,
                policy: FrameExclusionPolicy::BothSides,
            }],
        );

        let lines = layout_paragraph_in_frame(&para, &mut frame, &styles, 96.0)
            .expect("two usable intervals accept scalar text");

        assert_eq!(lines.len(), 2);
        assert_eq!(
            lines.iter().map(|line| line.text_start).collect::<Vec<_>>(),
            vec![0, 7]
        );
        assert_eq!(
            lines
                .iter()
                .map(|line| (line.column_start, line.segment_width))
                .collect::<Vec<_>>(),
            vec![(0, 3_000), (5_000, 4_000)]
        );
        assert_eq!(shared_metrics(&lines), vec![(100, 900, 900, 765, 540); 2]);
        assert!(lines[0].is_first_segment());
        assert!(!lines[0].is_last_segment());
        assert!(!lines[1].is_first_segment());
        assert!(lines[1].is_last_segment());
        assert_eq!(frame.row_count(), 1);
        assert_eq!(frame.top, 1_540);
    }

    #[test]
    fn frame_reflow_retries_a_taller_row_without_consuming_the_cursor() {
        a_frame_that_expects_the_stored_rows_admits_them_and_skips_the_reflow();
        width_neutrality_is_a_property_of_geometry_not_a_list_of_variants();
        body_stored_route_admits_only_width_neutral_structural_controls();
        hwp3_formatting_rebuild_preserves_legacy_stored_geometry_jurisdiction();
        frame_rejected_rows_reflow_without_propagating_cached_source_flags();
        picture_band_frame_fill_inherits_provenance_not_cached_row_state();
        let styles = styles(&[12.0, 20.0]);
        let para = paragraph(
            "abcdef ghijk",
            vec![
                CharShapeRef {
                    start_pos: 0,
                    char_shape_id: 0,
                },
                CharShapeRef {
                    start_pos: 7,
                    char_shape_id: 1,
                },
            ],
        );
        let mut frame = LayoutFrame::new(
            0..9_000,
            0,
            vec![FrameExclusion {
                horizontal: 4_000..5_000,
                vertical: 1_000..5_000,
                policy: FrameExclusionPolicy::BothSides,
            }],
        );

        let lines = layout_paragraph_in_frame(&para, &mut frame, &styles, 96.0)
            .expect("the taller retry restores the first interval's cursor");

        // The 12px trial has one full-width interval below the exclusion. The
        // 20px row reaches it, so retrying from the same cursor must produce
        // the two carved segments rather than an exhausted paragraph.
        assert_eq!(lines.len(), 2);
        assert_eq!(
            lines.iter().map(|line| line.text_start).collect::<Vec<_>>(),
            vec![0, 7]
        );
        assert_eq!(
            lines
                .iter()
                .map(|line| (line.column_start, line.segment_width))
                .collect::<Vec<_>>(),
            vec![(0, 4_000), (5_000, 4_000)]
        );
        assert_eq!(
            shared_metrics(&lines),
            vec![(0, 1_500, 1_500, 1_275, 900); 2]
        );
        assert_eq!(frame.row_count(), 1);
        assert_eq!(frame.top, 2_400);
    }

    fn a_frame_that_expects_the_stored_rows_admits_them_and_skips_the_reflow() {
        let styles = styles(&[12.0]);
        let mut para = paragraph(
            "alpha beta gamma delta",
            vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
        );
        para.line_segs = vec![
            LineSeg {
                text_start: 0,
                vertical_pos: 700,
                line_height: 321,
                text_height: 300,
                baseline_distance: 250,
                line_spacing: 17,
                column_start: 1_000,
                segment_width: 4_000,
                tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
            },
            LineSeg {
                // This deliberately is not a fresh word boundary. A matching
                // Frame must preserve the cached text partition verbatim.
                text_start: 2,
                vertical_pos: 1_038,
                line_height: 654,
                text_height: 600,
                baseline_distance: 500,
                line_spacing: 23,
                column_start: 1_000,
                segment_width: 4_000,
                tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
            },
        ];
        let mut frame = LayoutFrame::new(1_000..5_000, 700, Vec::new());

        // Reuse requires the current frame to reproduce the stored physical-row
        // key exactly. Only then may the cached text partition stand.
        let resolution = resolve_stored_line_segs_in_frame(
            &para,
            &mut frame,
            &styles,
            96.0,
            false,
            StoredRowMissPolicy::Reflow,
            false,
            &[],
            false,
        )
        .expect("a scalar cached paragraph is frame-resolvable");
        assert_eq!(resolution, StoredRowResolution::Stored);
        assert_eq!(frame.row_count(), 2);

        // Geometry is preserved because the carve reproduced it — that is the
        // admission test. Vertical metrics are **not**: §1.4.1 recomputes them
        // on both arms and writes them back over the stored record, so the
        // frame publishes what it computed, not what the file carried. The
        // stored heights here (321/654) are fixture values with no relation to
        // the 12pt char shape the provider measures.
        let projected = frame.project_line_segs();
        assert_eq!(projected.len(), 2);
        assert!(projected
            .iter()
            .zip(&para.line_segs)
            .all(|(row, stored)| row.text_start == stored.text_start
                && row.column_start == stored.column_start
                && row.segment_width == stored.segment_width));
        let computed = frame_metrics_for_line(12.0, 12.0, LineSpacingType::Percent, 160.0, 96.0);
        assert!(projected
            .iter()
            .all(|row| row.line_height == computed.line_height
                && row.line_spacing == computed.line_spacing));
        assert_eq!(
            frame.top,
            700 + 2 * (computed.line_height + computed.line_spacing)
        );
    }

    fn width_neutrality_is_a_property_of_geometry_not_a_list_of_variants() {
        // Every one of these contributes no inline width and owns no layout
        // box, so the frame owns their paragraph. Only `SectionDef`,
        // `ColumnDef` and `Field` used to qualify; a body paragraph carrying
        // any of the others had no layout owner at all.
        for control in [
            Control::SectionDef(Box::default()),
            Control::ColumnDef(Default::default()),
            Control::Field(Default::default()),
            Control::Bookmark(Default::default()),
            Control::PageNumberPos(Default::default()),
            Control::PageHide(Default::default()),
            Control::HiddenComment(Box::default()),
            // HWP3 keeps hyperlinks as their own control. HWP5/HWPX turn `%hlk`
            // into a `Control::Field` by a prefix test, which is the only
            // reason those ever reached the frame.
            Control::Hyperlink(Default::default()),
            Control::AutoNumber(Default::default()),
            Control::NewNumber(Default::default()),
            Control::Unknown(Default::default()),
        ] {
            assert!(
                control_is_width_neutral_marker(&control),
                "{control:?} has no geometry, so the frame must own its paragraph"
            );
        }

        // These resolve their own geometry — inline or floating — so the frame
        // must decline and leave them with their established owner. A body
        // frame carries no exclusion, so claiming a floating object's paragraph
        // would flatten the wrap it cannot see.
        for control in [
            Control::Table(Box::default()),
            Control::Shape(Box::new(crate::model::shape::ShapeObject::Rectangle(
                Default::default(),
            ))),
            Control::Picture(Box::default()),
            Control::Equation(Box::default()),
            Control::Form(Box::default()),
            Control::Header(Box::default()),
            Control::Footer(Box::default()),
            Control::Footnote(Box::default()),
            Control::Endnote(Box::default()),
        ] {
            assert!(
                !control_is_width_neutral_marker(&control),
                "{control:?} owns its own layout box"
            );
        }
    }

    fn body_stored_route_admits_only_width_neutral_structural_controls() {
        let styles = styles(&[12.0]);
        let mut structural = paragraph(
            "section body",
            vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
        );
        structural.line_segs = vec![LineSeg {
            vertical_pos: 100,
            line_height: 900,
            text_height: 900,
            baseline_distance: 765,
            line_spacing: 540,
            column_start: 0,
            segment_width: 9_000,
            tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
            ..Default::default()
        }];
        structural.controls = vec![
            Control::SectionDef(Box::default()),
            Control::ColumnDef(Default::default()),
        ];
        assert!(supports_cached_body_frame_controls(&structural));
        let mut structural_frame = LayoutFrame::new(0..9_000, 100, Vec::new());
        assert!(matches!(
            resolve_stored_line_segs_in_frame(
                &structural,
                &mut structural_frame,
                &styles,
                96.0,
                false,
                StoredRowMissPolicy::Reflow,
                false,
                &[],
                false,
            ),
            Some(StoredRowResolution::Stored)
        ));
        // Width-neutral markers do not move the carve, so production admission
        // has committed the matching cached row into the frame.
        assert_eq!(structural_frame.row_count(), 1);
        assert_eq!(
            structural_frame
                .project_line_segs()
                .iter()
                .map(|line| (line.column_start, line.segment_width))
                .collect::<Vec<_>>(),
            vec![(0, 9_000)]
        );

        let mut specialized = structural.clone();
        specialized.controls = vec![Control::Table(Box::default())];
        assert!(!supports_cached_body_frame_controls(&specialized));
        let mut specialized_frame = LayoutFrame::new(0..9_000, 100, Vec::new());
        let checkpoint = specialized_frame.clone();
        assert!(resolve_stored_line_segs_in_frame(
            &specialized,
            &mut specialized_frame,
            &styles,
            96.0,
            false,
            StoredRowMissPolicy::Reflow,
            true,
            &[],
            false,
        )
        .is_none());
        assert_eq!(specialized_frame, checkpoint);

        // A Square exclusion can leave one slot per row and still change that
        // slot when the band ends. An exclusion-less body frame cannot infer
        // the missing band from these cached outputs, so varying single-slot
        // geometry is unmodelled rather than a reason to flatten and reflow.
        let mut varying_single_slot = structural.clone();
        varying_single_slot.controls.clear();
        varying_single_slot.line_segs = vec![
            LineSeg {
                text_start: 0,
                column_start: 0,
                segment_width: 4_000,
                tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
                ..structural.line_segs[0].clone()
            },
            LineSeg {
                text_start: 4,
                column_start: 0,
                segment_width: 9_000,
                tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
                ..structural.line_segs[0].clone()
            },
        ];
        let mut scalar_frame = LayoutFrame::new(0..9_000, 100, Vec::new());
        let scalar_checkpoint = scalar_frame.clone();
        assert!(resolve_stored_line_segs_in_frame(
            &varying_single_slot,
            &mut scalar_frame,
            &styles,
            96.0,
            false,
            StoredRowMissPolicy::Reflow,
            false,
            &[],
            false,
        )
        .is_none());
        assert_eq!(scalar_frame, scalar_checkpoint);

        let mut empty_external_carrier = structural.clone();
        empty_external_carrier.text.clear();
        empty_external_carrier.char_offsets.clear();
        empty_external_carrier.char_count = 1;
        empty_external_carrier.controls.clear();
        empty_external_carrier.line_segs = vec![LineSeg {
            text_start: 0,
            column_start: 4_000,
            segment_width: 5_000,
            tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
            ..structural.line_segs[0].clone()
        }];
        let mut carrier_frame = LayoutFrame::new(0..9_000, 100, Vec::new());
        let carrier_checkpoint = carrier_frame.clone();
        assert!(resolve_stored_line_segs_in_frame(
            &empty_external_carrier,
            &mut carrier_frame,
            &styles,
            96.0,
            false,
            StoredRowMissPolicy::Reflow,
            false,
            &[],
            false,
        )
        .is_none());
        assert_eq!(carrier_frame, carrier_checkpoint);
    }

    fn hwp3_formatting_rebuild_preserves_legacy_stored_geometry_jurisdiction() {
        use crate::document_core::DocumentCore;
        use std::fs;
        use std::path::Path;

        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("samples/issue1892_hwp3_drawing_group_roundtrip.hwp");
        let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path:?}: {error}"));
        let mut core = DocumentCore::from_bytes(&bytes).expect("load HWP3 formatting fixture");
        assert!(
            core.document.layout_profile().legacy_hwp3_stored_geometry(),
            "the HWP3 fixture must retain legacy stored-geometry jurisdiction"
        );

        // Choose a plain, nonempty single-row paragraph. With no controls and
        // no varying slots, only HWP3 lineage can make this mismatching Frame
        // unmodelled; clearing the lineage flag below proves the reversal.
        let (section_index, paragraph_index) = core
            .document
            .sections
            .iter()
            .enumerate()
            .find_map(|(section_index, section)| {
                section
                    .paragraphs
                    .iter()
                    .enumerate()
                    .find(|(_, paragraph)| {
                        !paragraph.text.trim().is_empty()
                            && paragraph.controls.is_empty()
                            && paragraph.line_segs.len() == 1
                            && paragraph.line_segs[0].is_first_segment()
                            && paragraph.line_segs[0].is_last_segment()
                            && paragraph.line_segs[0].segment_width > 2_400
                    })
                    .map(|(paragraph_index, _)| (section_index, paragraph_index))
            })
            .expect("fixture has a plain legacy stored row");
        let stored_before = line_fields(
            &core.document.sections[section_index].paragraphs[paragraph_index].line_segs,
        );

        // Underline is paint-only, but the public formatting lifecycle still
        // calls rebuild_section(). The legacy row itself must remain untouched.
        core.apply_char_format_native(
            section_index,
            paragraph_index,
            0,
            1,
            r#"{"underline":true}"#,
        )
        .expect("apply paint-only format");
        assert_eq!(
            line_fields(
                &core.document.sections[section_index].paragraphs[paragraph_index].line_segs,
            ),
            stored_before
        );
        assert!(core.document.layout_profile().legacy_hwp3_stored_geometry());

        let paragraph = &core.document.sections[section_index].paragraphs[paragraph_index];
        let stored = &paragraph.line_segs[0];
        let frame_horizontal = stored.column_start.saturating_add(1_200)
            ..stored.column_start.saturating_add(stored.segment_width);

        let mut ordinary_frame =
            LayoutFrame::new(frame_horizontal.clone(), stored.vertical_pos, Vec::new());
        assert!(matches!(
            resolve_stored_line_segs_in_frame(
                paragraph,
                &mut ordinary_frame,
                &core.styles,
                96.0,
                false,
                StoredRowMissPolicy::Reflow,
                false,
                &[],
                false,
            ),
            Some(StoredRowResolution::Reflowed)
        ));

        let mut legacy_frame = LayoutFrame::new(frame_horizontal, stored.vertical_pos, Vec::new());
        assert!(
            resolve_stored_line_segs_in_frame(
                paragraph,
                &mut legacy_frame,
                &core.styles,
                96.0,
                true,
                StoredRowMissPolicy::Reflow,
                false,
                &[],
                false,
            )
            .is_none(),
            "untouched HWP3 stored origin remains outside the common Frame's jurisdiction"
        );
    }

    fn frame_rejected_rows_reflow_without_propagating_cached_source_flags() {
        let styles = styles(&[12.0]);
        let mut para = paragraph(
            "abcdef ghijkl",
            vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
        );
        para.line_segs = vec![LineSeg {
            text_start: 0,
            vertical_pos: 100,
            line_height: 900,
            text_height: 900,
            baseline_distance: 765,
            line_spacing: 540,
            column_start: 0,
            segment_width: 9_000,
            tag: LineSeg::TAG_SINGLE_SEGMENT_LINE
                | LineSeg::TAG_FIRST_LINE_OF_PAGE
                | LineSeg::TAG_FIRST_LINE_OF_COLUMN
                | LineSeg::TAG_EMPTY_SEGMENT,
        }];
        let mut frame = LayoutFrame::new(
            0..9_000,
            100,
            vec![FrameExclusion {
                horizontal: 3_000..5_000,
                vertical: 0..10_000,
                policy: FrameExclusionPolicy::BothSides,
            }],
        );

        let resolution = resolve_stored_line_segs_in_frame(
            &para,
            &mut frame,
            &styles,
            96.0,
            false,
            StoredRowMissPolicy::Reflow,
            false,
            &[],
            false,
        )
        .expect("a scalar cached paragraph is frame-resolvable");

        let StoredRowResolution::Reflowed = resolution else {
            panic!("rows differing from the frame expectation must reflow");
        };
        // The frame holds the rows now; projecting is the only way out.
        let lines = frame.project_line_segs();
        assert_eq!(
            lines
                .iter()
                .map(|line| (line.text_start, line.column_start, line.segment_width))
                .collect::<Vec<_>>(),
            vec![(0, 0, 3_000), (7, 5_000, 4_000)]
        );
        assert_eq!(frame.row_count(), 1);
        assert_eq!(frame.top, 1_540);
        let rejected_cache_flags = LineSeg::TAG_FIRST_LINE_OF_PAGE
            | LineSeg::TAG_FIRST_LINE_OF_COLUMN
            | LineSeg::TAG_EMPTY_SEGMENT;
        assert!(lines
            .iter()
            .all(|line| line.tag & rejected_cache_flags == 0));
        assert!(lines
            .iter()
            .all(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0));
    }

    fn picture_band_frame_fill_inherits_provenance_not_cached_row_state() {
        let styles = styles(&[12.0]);
        let mut para = paragraph(
            "alpha beta gamma delta epsilon zeta eta theta iota kappa",
            vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
        );
        let cached_row_flags = LineSeg::TAG_FIRST_LINE_OF_PAGE
            | LineSeg::TAG_FIRST_LINE_OF_COLUMN
            | LineSeg::TAG_EMPTY_SEGMENT
            | LineSeg::TAG_AUTO_HYPHENATION
            | LineSeg::TAG_INDENTATION
            | LineSeg::TAG_PARAGRAPH_HEAD;
        para.line_segs = vec![LineSeg {
            tag: LineSeg::TAG_SINGLE_SEGMENT_LINE | cached_row_flags,
            ..Default::default()
        }];

        let fill = |paragraph: &Paragraph| {
            let mut frame = LayoutFrame::new(0..3_000, 0, Vec::new());
            layout_paragraph_in_frame(paragraph, &mut frame, &styles, 96.0)
                .expect("Picture-band fill must produce fresh rows")
        };
        let mut picture_band_input = para;
        picture_band_input.line_segs.clear();
        let synthetic = fill(&picture_band_input);
        assert!(synthetic.len() > 1, "fixture must exercise later rows");
        assert!(synthetic
            .iter()
            .all(|line| line.tag & cached_row_flags == 0));
        assert!(synthetic
            .iter()
            .all(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0));
    }

    #[test]
    fn eligible_scalar_reflow_projects_the_frozen_scalar_oracle() {
        let styles = styles(&[12.0]);
        let mut para = paragraph(
            "alpha beta gamma delta epsilon",
            vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
        );
        para.line_segs = vec![LineSeg {
            vertical_pos: 321,
            tag: LineSeg::TAG_SINGLE_SEGMENT_LINE | LineSeg::TAG_IMPLEMENTATION_PROPERTY,
            ..Default::default()
        }];
        let mut expected = frozen_scalar_projection(&para, 50.0, &styles, 96.0);
        assert!(expected.len() > 1, "fixture must exercise row recurrence");
        // [#7412] 셀 내용 상자는 한/글 저장본처럼 4 HWPUNIT 격자로 내린 폭(3750 → 3748)을
        // 발행한다. 줄 나눔은 동결 오라클과 같아야 하므로 폭 필드만 격자 값으로 맞춘다.
        for line in &mut expected {
            line.segment_width -= line.segment_width.rem_euclid(4);
        }

        reflow_line_segs(
            &mut para,
            ParagraphBox::content_width_px(50.0, 96.0),
            &styles,
            96.0,
        );

        assert_eq!(line_fields(&para.line_segs), line_fields(&expected));
        assert!(para
            .line_segs
            .iter()
            .all(|line| line.segment_width == 3_748 && line.column_start == 0));
        assert_eq!(para.line_segs[0].vertical_pos, 321);
    }

    #[test]
    fn picture_band_uses_para_reference_not_text_frame_for_right_aligned_picture() {
        use crate::model::image::Picture;
        use crate::model::shape::{HorzAlign, HorzRelTo, TextFlow, TextWrap, VertAlign, VertRelTo};

        const DPI: f64 = 96.0;
        const COLUMN_WIDTH: i32 = 15_000;
        const MARGIN_LEFT: i32 = 1_500;
        const MARGIN_RIGHT: i32 = 3_000;
        const PICTURE_WIDTH: u32 = 3_000;

        let mut styles = styles(&[12.0]);
        styles.para_styles[0].margin_left = crate::renderer::hwpunit_to_px(MARGIN_LEFT, DPI);
        styles.para_styles[0].margin_right = crate::renderer::hwpunit_to_px(MARGIN_RIGHT, DPI);
        let text_frame = MARGIN_LEFT..COLUMN_WIDTH - MARGIN_RIGHT;
        let paragraph_reference = picture_band_paragraph_reference(&(0..COLUMN_WIDTH), MARGIN_LEFT)
            .expect("host left margin leaves a usable Paragraph reference");
        assert_eq!(paragraph_reference, MARGIN_LEFT..COLUMN_WIDTH);
        assert_ne!(text_frame, paragraph_reference);

        let picture = Picture {
            common: crate::model::shape::CommonObjAttr {
                width: PICTURE_WIDTH,
                height: 600,
                text_wrap: TextWrap::Square,
                text_flow: TextFlow::BothSides,
                vert_rel_to: VertRelTo::Para,
                vert_align: VertAlign::Top,
                horz_rel_to: HorzRelTo::Para,
                horz_align: HorzAlign::Right,
                ..Default::default()
            },
            ..Default::default()
        };
        let expected_exclusion = crate::renderer::float_placement::resolve_picture_exclusion(
            &picture,
            0..COLUMN_WIDTH,
            paragraph_reference.clone(),
            0,
            crate::renderer::float_placement::PaperOrigin::default(),
        )
        .expect("supported Paragraph-relative Picture");
        assert_eq!(expected_exclusion.horizontal, 12_000..15_000);

        let mut host = paragraph(
            "x",
            vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
        );
        host.controls.push(Control::Picture(Box::new(picture)));

        let band = layout_picture_band(
            &[host],
            0,
            crate::renderer::hwpunit_to_px(COLUMN_WIDTH, DPI),
            &styles,
            DPI,
            (0.0, 0.0),
        )
        .expect("the one-row Paragraph-relative Picture band");

        assert_eq!(band.paragraph_range, 0..1);
        assert_eq!(band.line_segs[0].len(), 1);
        assert_eq!(band.line_segs[0][0].column_start, text_frame.start);
        assert_eq!(
            band.line_segs[0][0].segment_width,
            text_frame.end - text_frame.start,
            "the right-aligned Para exclusion begins at the text frame's end"
        );
    }

    #[test]
    fn pic2_two_picture_host_is_explicitly_outside_the_one_picture_band_contract() {
        use crate::model::page::ColumnDef;
        use crate::renderer::page_layout::PageLayoutInfo;

        const DPI: f64 = 96.0;
        let bytes = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/pic2.hwp"),
        )
        .expect("pic2 fixture");
        let document = crate::parse_document(&bytes).expect("parse pic2 fixture");
        let section = &document.sections[0];
        let column_def = section.paragraphs[..=0]
            .iter()
            .flat_map(|paragraph| &paragraph.controls)
            .filter_map(|control| match control {
                Control::ColumnDef(column) => Some(column.clone()),
                _ => None,
            })
            .next_back()
            .unwrap_or_else(ColumnDef::default);
        let page_layout =
            PageLayoutInfo::from_page_def(&section.section_def.page_def, &column_def, DPI);
        let column_width = page_layout.column_areas[0].width;
        let styles = crate::renderer::style_resolver::resolve_styles(&document.doc_info, DPI);

        assert_eq!(
            section.paragraphs[0]
                .controls
                .iter()
                .filter(|control| {
                    matches!(control, Control::Picture(picture) if !picture.common.treat_as_char)
                })
                .count(),
            2,
            "fixture premise: pic2's first paragraph has two floating pictures"
        );
        assert!(
            layout_picture_band(
                &section.paragraphs,
                0,
                column_width,
                &styles,
                DPI,
                (0.0, 0.0)
            )
            .is_none(),
            "two floating pictures are deliberately not a one-picture band"
        );
    }
}

#[cfg(test)]
mod utf16_offset_tests {
    use super::*;

    #[test]
    fn trailing_physical_line_preserves_control_stream_end_offset() {
        let mut para = Paragraph {
            text: "가\n".to_string(),
            // visible text 앞에 16 UTF-16 unit의 control stream gap이 있다.
            char_offsets: vec![16, 17],
            ..Default::default()
        };

        reflow_line_segs(
            &mut para,
            ParagraphBox::content_width_px(500.0, 96.0),
            &ResolvedStyleSet::default(),
            96.0,
        );

        assert_eq!(para.line_segs.len(), 2);
        assert_eq!(para.line_segs[1].text_start, 18);
    }

    #[test]
    fn missing_char_offsets_count_supplementary_unicode_as_utf16_units() {
        let para = Paragraph {
            text: "😀\n".to_string(),
            ..Default::default()
        };

        assert_eq!(char_index_to_utf16_offset(&para, 2), 3);
    }
}
