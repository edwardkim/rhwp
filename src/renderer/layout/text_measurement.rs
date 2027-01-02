//! 텍스트 폭 측정, 문자 클러스터 분할, CJK 판별 관련 함수

use super::super::font_metrics_data;
use super::super::kerning::{ExactFontSourceHandle, KerningRunMeasurement, KerningSourceSession};
use super::super::style_resolver::{ResolvedCharStyle, ResolvedStyleSet};
use super::super::symbol_slot_supply;
use super::super::{TabLeaderInfo, TabStop, TextStyle};

mod inline_right_tab;
mod kopub_cjk_coverage;
mod kopub_symbol_advances;

// ── TextMeasurer trait ──────────────────────────────────────────────

/// 텍스트 폭 측정 추상화 트레이트
///
/// 텍스트 측정 구현체를 추상화한다.
/// - EmbeddedTextMeasurer: 내장 폰트 메트릭 기반 (native/WASM 공통 기본값)
pub trait TextMeasurer {
    /// 텍스트 전체 폭 추정 (px)
    fn estimate_text_width(&self, text: &str, style: &TextStyle) -> f64;
    /// 글자별 X 위치 경계값 계산 (N글자 → N+1개 경계)
    fn compute_char_positions(&self, text: &str, style: &TextStyle) -> Vec<f64>;
}

// ── 공통 헬퍼 ───────────────────────────────────────────────────────

pub(super) use super::super::conjoining_jamo::cluster_lengths as build_cluster_len;
use super::super::conjoining_jamo::{is_hangul_choseong, is_hangul_jongseong, is_hangul_jungseong};
pub(crate) fn build_cluster_len_with_storage<S: crate::storage::Storage>(
    chars: &[char],
    storage: &S,
) -> Result<Vec<u8>, S::Error> {
    storage.bytes(chars.len())?;
    Ok(build_cluster_len(chars))
}

/// [#2279] 자간(%)의 픽셀 기여 — 한글은 자간을 **해당 글자의 진행폭 비례**로
/// 적용한다 (fs-비례 아님). 무신축 Justify 마지막 줄 실측(36392557 pi34,
/// 휴먼명조 '*' 14pt 자간 -9%/장평 96%: 0.44em = 0.5×0.96×0.91)으로 확정.
/// 전각(1.0em) 글자는 fs-비례와 동일하므로 CJK 자간 동작은 불변이고,
/// 반각/좁은 글자에서만 압축·확장이 글자폭에 비례해 정확해진다.
/// style.letter_spacing 은 fs×% 로 저장되어 있으므로 (base/fs) 로 환산한다.
#[inline]
fn glyph_letter_spacing(letter_spacing_px: f64, glyph_base_px: f64, font_size: f64) -> f64 {
    if font_size <= 0.0 {
        return letter_spacing_px;
    }
    letter_spacing_px * (glyph_base_px / font_size)
}

/// 한/글 장치 격자의 한 단위(HWPUNIT). 한/글은 글자 전진폭을 1800dpi 장치 단위
/// (= 4 HWPUNIT)의 정수로 정한다.
const HANCOM_DEVICE_UNIT_HU: f64 = 4.0;

/// [#7702] 한/글이 놓는 글자 전진폭(px).
///
/// 한/글 2020·2024 Print PDF 의 글자 원점(굴림체·한컴돋움·휴먼명조, 크기 8~20pt ×
/// 장평 50~150% × 상대 크기 80~125% × 자간 −10~+10%)이 모두 다음 계산과 일치한다.
///
/// 1. `ppem` = ⌊상대 크기를 적용한 글자 크기(HU) / 4⌋
/// 2. 전진 단위 = 장평 100% 면 em비 × ppem 을 반올림(공백만 내림),
///    아니면 ⌊em비 × ppem × 장평⌋. 공백은 장평과 무관하게 ⌊em비 × ppem⌋ 을 먼저 내리고
///    장평을 곱해 반올림한다.
/// 3. 자간 단위 = 자간 비율 × 전진 단위를 반올림(정확히 ½ 이면 0 에서 먼 쪽)
/// 4. 전진폭 = (전진 단위 + 자간 단위) × 4 HU
///
/// `em_fraction` 은 글리프 전진폭 / 글자 크기, `spacing_fraction` 은 자간 % / 100 이다.
/// 2 의 공백 내림은 반각 공백이 정확히 ½ 단위에 걸리는 크기(7·9·11·13·15pt)에서
/// 굴림체·한양신명조 모두 내림이고, 같은 크기의 반각 숫자는 올림인 데서 나온다.
/// 장평이 있는 공백은 한양신명조 7·9·10·11·13pt × 장평 75~120% 의 「가 」 간격(한/글 2020)이
/// ⌊em비 × ppem × 장평⌋ 이 아니라 위 계산을 따른다 — 10pt 장평 98% 에서 반각 125 단위가
/// 122.5 가 되어 내림이면 122, 한/글은 123 이다.
fn hancom_device_advance_px(
    em_fraction: f64,
    font_size: f64,
    ratio: f64,
    spacing_fraction: f64,
    is_space: bool,
) -> f64 {
    const EPS: f64 = 1e-6;
    if font_size <= 0.0 || em_fraction <= 0.0 {
        return 0.0;
    }
    let ppem = (font_size * 75.0 / HANCOM_DEVICE_UNIT_HU + EPS).floor();
    let advance_units = if is_space {
        let base_units = (em_fraction * ppem + EPS).floor();
        if (ratio - 1.0).abs() <= EPS {
            base_units
        } else {
            (base_units * ratio + 0.5 + EPS).floor()
        }
    } else if (ratio - 1.0).abs() <= EPS {
        (em_fraction * ppem + 0.5 + EPS).floor()
    } else {
        (em_fraction * ppem * ratio + EPS).floor()
    };
    let spacing = spacing_fraction * advance_units;
    let spacing_units = spacing.signum() * (spacing.abs() + 0.5 + EPS).floor();
    (advance_units + spacing_units) * HANCOM_DEVICE_UNIT_HU / 75.0
}

/// 스타일에서 공통 파라미터 추출 (font_size, ratio, tab_w)
fn style_params(style: &TextStyle) -> (f64, f64, f64) {
    let base_font_size = style.effective_font_size();
    // [#5756] 위/아래첨자 run 의 **전진폭**은 선택한 계약의 그리는 크기를 따른다.
    // 한글 저장 lineseg 실측(156732409 3쪽): 위첨자 전진을 본문 크기로 재면
    // 칸 안쪽 폭 327.95px 에 담긴 40글자가 382.9px 로 늘어 칸 오른쪽 괘선 밖
    // 54.9px 에 찍힌다 — 0.7배로 재면 327.4px 로 저장 줄바꿈(textpos)과 정확히
    // 맞는다. 자간/장평은 크기 비례라 함께 줄어든다. 탭 폭 기본값은 본문 크기
    // 기준을 유지한다.
    let font_size = style.script_font_size(base_font_size);
    let ratio = if style.ratio > 0.0 { style.ratio } else { 1.0 };
    let tab_w = if style.default_tab_width > 0.0 {
        style.default_tab_width
    } else {
        base_font_size * 4.0
    };
    (font_size, ratio, tab_w)
}

/// 재조판 반각 빈칸은 글리프의 위/아래첨자 축소가 아니라 본문 em 격자를
/// 소비한다. 독립 한컴 Print의 `0.509cd/m2 이상`은 첨자2 뒤 빈칸도 앞의
/// 본문 빈칸과 같은 advance/양쪽 정렬 증가분을 가진다. 저장 글꼴 공백은
/// 기존 경로를 유지하고, 줄 채움과 paint가 같은 layout_half_space를 읽는다.
fn reflow_space_font_size(style: &TextStyle) -> f64 {
    // 원본에서 해소된 0 크기의 안내문도 빈칸을 소유하지만 전진폭은 0이다.
    // 미해소 스타일의 기본 크기만 일반 글리프와 같은 계약으로 공급한다.
    let size = style.effective_font_size();
    // 명시한 글꼴 공백과 앞 언어에서 상속한 반각 전진은 기존 em을 쓴다.
    // 그 외 반각은 한글 슬롯의 em을 소비한다. 독립 Print의 영문 상대 크기
    // 100/106/120% 대조군은 글리프만 커지고 낱말 공백은 일정하다.
    if style.font_space_em.is_none() {
        if let Some(em) = style.layout_half_space_em {
            return size * 2.0 * em;
        }
    }
    size
}

/// 데스크톱 Print의 일반 첨자 공백은 본문 em을 유지한다. useFontSpace로
/// 명시한 실제 글꼴 공백만 첨자 글리프와 함께 축소한다. 독립 2020·2024
/// Print의 3글꼴×3크기×두 공백 속성 대조를 근거로 저장/재조판이 같은
/// 공백 결정을 소비한다. 상속한 반각 em은 명시적 글꼴 공백과 구별한다.
fn space_metric_font_size(style: &TextStyle, glyph_size: f64, regenerated: bool) -> f64 {
    let desktop_script = (style.superscript || style.subscript)
        && style.script_metrics == super::super::script_metrics::ScriptMetricsContract::Hangul2024;
    if desktop_script && style.font_space_em.is_some() && !style.inherited_half_space_em {
        glyph_size
    } else if regenerated || desktop_script {
        reflow_space_font_size(style)
    } else {
        glyph_size
    }
}

/// inline_tabs ext[2] 에서 탭 종류를 추출.
///
/// HWP `tab_extended` 포맷 (PR #292 / Task #290 실증):
/// - high byte = 탭 종류 enum+1 (1=LEFT, 2=RIGHT, 3=CENTER, 4=DECIMAL)
/// - low  byte = fill_type (TabDef.fill 과 동일)
///
/// 기존 코드는 `ext[2]` 전체 u16 을 탭 종류로 해석하여 실제 HWP 값(최소 256)과
/// 매칭 실패. 이 헬퍼로 고바이트만 추출해 0~4 값으로 정규화.
#[inline]
pub(super) fn inline_tab_type(ext: &[u16; 7]) -> u8 {
    ((ext[2] >> 8) & 0xFF) as u8
}

/// 저장 줄이 전진을 확정한 채움 오른쪽 탭인가. 이 탭 뒤 내용의 시작은 탭 정지가 아니라
/// 저장 전진이 정한다(`inline_right_tab::text_start`).
pub(super) fn tab_ext_is_stored_right_leader(ext: &[u16; 7]) -> bool {
    ext[2] >> 8 == 2
        && ext[2] & 0xff != 0
        && (ext[0] != 0 || ext[1] != 0)
        && !crate::model::paragraph::tab_ext_is_placeholder(ext)
}

/// 현재 절대 위치에서 다음 탭 정지를 찾는다.
///
/// Returns (position, tab_type, fill_type).
/// 커스텀 탭이 없으면 기본 등간격 탭을 사용한다.
pub(crate) fn find_next_tab_stop(
    abs_x: f64,
    tab_stops: &[TabStop],
    default_tab_width: f64,
    auto_tab_right: bool,
    available_width: f64,
    text_start_offset: f64,
) -> (f64, u8, u8) {
    let right_edge = text_start_offset + available_width;
    // 커스텀 탭 정지에서 현재 위치 뒤의 첫 번째 검색
    for ts in tab_stops {
        // 명시적 오른쪽 정지는 단 기준 좌표다. 문단 여백을 다시 더하지 않고,
        // 현재 셀/줄의 우단 안에 있는 정지는 보존한다. 원 문서 폭으로 저장된
        // 정지가 더 좁은 셀 우단을 넘으면 그 셀의 정렬 프레임을 사용한다.
        // #6800의 85040HU 정지는 셀 안에서 566.93px가 아닌 가용 우단에 정렬된다.
        // 여백을 뺀 available_width만 비교하면 정상 들여쓰기 정지도 짧아진다.
        let pos = if ts.tab_type == 1 && available_width > 0.0 && ts.position > right_edge {
            right_edge
        } else if ts.tab_type != 1 && ts.position > available_width && available_width > 0.0 {
            available_width
        } else {
            ts.position
        };
        if pos > abs_x + 0.5 {
            return (pos, ts.tab_type, ts.fill_type);
        }
    }
    // auto_tab_right: 커스텀 탭이 모두 지나갔으면 오른쪽 끝을 right 탭으로
    if auto_tab_right && available_width > 0.0 && right_edge > abs_x + 0.5 {
        return (right_edge, 1, 0); // 명시적 탭과 같은 단 기준 좌표
    }
    // 기본 등간격 탭
    let tab_w = if default_tab_width > 0.0 {
        default_tab_width
    } else {
        48.0
    };
    let next = ((abs_x / tab_w).floor() + 1.0) * tab_w;
    (next, 0, 0) // type=0(왼쪽), fill=0(없음)
}

/// 지정 인덱스부터 다음 탭(또는 문자열 끝)까지의 세그먼트 폭을 측정한다.
fn measure_segment_from(
    chars: &[char],
    cluster_len: &[u8],
    start: usize,
    char_width: &dyn Fn(usize) -> f64,
) -> f64 {
    let mut w = 0.0;
    for i in start..chars.len() {
        if chars[i] == '\t' {
            break;
        }
        if cluster_len[i] == 0 {
            continue;
        }
        w += char_width(i);
    }
    w
}

fn tab_suffix_is_ascii_page_number(chars: &[char], start: usize) -> bool {
    let mut seen_digit = false;
    for ch in chars.iter().skip(start) {
        if *ch == '\t' {
            return false;
        }
        if ch.is_whitespace() {
            continue;
        }
        if ch.is_ascii_digit() {
            seen_digit = true;
            continue;
        }
        return false;
    }
    seen_digit
}

fn right_leader_tab_target_rel(style: &TextStyle) -> Option<f64> {
    super::leader_tab::right_aligned_target(style, !style.inline_tabs.is_empty())
        .map(|target| target - style.line_x_offset)
}

fn right_leader_tab_fill(style: &TextStyle) -> Option<u8> {
    style
        .tab_stops
        .iter()
        .rev()
        .find(|tab| tab.tab_type == 1 && tab.fill_type != 0)
        .map(|tab| tab.fill_type)
}

/// 탭 문자의 위치로부터 탭 리더 정보를 추출한다.
pub fn extract_tab_leaders(text: &str, positions: &[f64], style: &TextStyle) -> Vec<TabLeaderInfo> {
    extract_tab_leaders_with_extended(text, positions, style, &[])
}

/// 탭 리더 추출 (tab_extended 지원)
/// tab_extended: HWPX 인라인 탭 또는 HWP 탭 확장 데이터
/// (ext[0..2] = 탭 폭(UINT32), ext[2] = (탭 종류 << 8) | 채움 종류)
/// [#7292] 점끌기 앞 여백 — 뒤 여백과 같은 `0.25em`.
///
/// 한/글은 탭 채움을 앞 글자에 붙이지 않고 한 칸 비우고 시작한다. 두 정본에서 같은
/// 비율이 나온다(`pdftotext -bbox` 의 advance 상자 기준).
///
/// ```text
///   문서                              앞 여백    그 줄 em    비율
///   1170000-200500003 (한/글 2020)   2.8~2.9pt  11.5~12.5pt  0.23~0.24 em
///   mydocs/pr/assets/issue7445/ktx-toc27/KTX.hwp   (한/글 2022)   3.7pt      15.0pt       0.247 em
/// ```
///
/// 종전에는 이 여백이 **0**(탭 시작에 바로 붙임)이라 같은 줄에 점이 3~4개 더 들어가고
/// 글자에 붙어 보였다(정본 63·92개 ↔ 우리 66·96개).
///
/// ⚠ 뒤 여백은 규칙이 아니다 — 점은 항상 같은 x 에서 끝나고(탭 정지점) 쪽번호가 오른쪽
/// 정렬되므로, 그 사이 간격은 번호 폭에 따라 달라진다(정본 실측 5.76pt ↔ 9.2pt).
/// 그래서 종전 `0.25em` 을 그대로 둔다.
pub const TAB_LEADER_HEAD_GAP_EM: f64 = 0.25;

pub fn extract_tab_leaders_with_extended(
    text: &str,
    positions: &[f64],
    style: &TextStyle,
    tab_extended: &[[u16; 7]],
) -> Vec<TabLeaderInfo> {
    let chars: Vec<char> = text.chars().collect();
    let tab_w = if style.default_tab_width > 0.0 {
        style.default_tab_width
    } else {
        48.0
    };
    let mut leaders = Vec::new();
    let mut tab_idx = 0usize; // tab_extended 인덱스
    for (i, c) in text.chars().enumerate() {
        if c == '\t' && i + 1 < positions.len() {
            // A stored left or right tab with an explicit empty fill owns its advance.
            // Replaying a later TabDef leader here invents ink that the saved
            // tab never carried (for example, a short terminal tab in a narrow
            // column, or a contents line whose right tab Print leaves blank:
            // docs#592 p5). The run-relative inline list has the correct ordinal.
            if style.inline_tabs.get(tab_idx).is_some_and(|extension| {
                matches!(extension[2], 0x0100 | 0x0200) && (extension[0] != 0 || extension[1] != 0)
            }) {
                tab_idx += 1;
                continue;
            }
            let before_x = positions[i];
            let after_x = positions[i + 1];
            let has_more_tabs_after = chars.iter().skip(i + 1).any(|ch| *ch == '\t');
            let tabdef_page_number_fill = if tab_extended.is_empty()
                && !has_more_tabs_after
                && tab_suffix_is_ascii_page_number(&chars, i + 1)
            {
                right_leader_tab_fill(style)
            } else {
                None
            };

            // 1. tab_extended 에서 채움 종류 가져오기 (HWP5/HWPX 인라인 탭)
            // 인라인 탭 확장 레코드는 ext[0..2] = 탭 폭(UINT32 저/고워드),
            // ext[2] = (탭 종류 << 8) | 채움 종류 다. 위치 계산부(`inline_tab_x` 의
            // `fill_low = tab_type_raw & 0xFF`)와 같은 자리를 봐야 한다.
            // ext[1] 은 탭 폭의 상위 16비트라 목차 탭 폭(수만 HWPUNIT)에서는 늘 0 →
            // `leader` 가 붙은 탭도 채움 없음으로 읽혀 리더가 통째로 사라졌다 (#5799).
            let ext_fill = if tab_idx < tab_extended.len() {
                (tab_extended[tab_idx][2] & 0x00FF) as u8
            } else {
                0
            };

            // 2. TabDef에서 fill_type 가져오기 (HWP TabDef)
            let tabdef_fill = if let Some(fill) = tabdef_page_number_fill {
                fill
            } else if !style.tab_stops.is_empty() || style.auto_tab_right {
                let abs_before = style.line_x_offset + before_x;
                let (_, _, ft) = find_next_tab_stop(
                    abs_before,
                    &style.tab_stops,
                    tab_w,
                    style.auto_tab_right,
                    style.available_width,
                    style.text_start_offset,
                );
                ft
            } else {
                0
            };

            // 둘 중 하나라도 fill이 있으면 리더 추가
            // 오른쪽 정렬 텍스트 앞에 공백 1개 간격 확보
            let fill_type = if ext_fill > 0 { ext_fill } else { tabdef_fill };
            if fill_type > 0 && after_x > before_x + 1.0 {
                // [#7292] 앞 여백은 종전에 0 이었다 — 상수 주석의 정본 실측을 본다.
                let head_gap = style.font_size * TAB_LEADER_HEAD_GAP_EM;
                let space_gap = style.font_size * 0.25;
                let content_x = text.chars().enumerate().skip(i + 1).find_map(|(j, ch)| {
                    if ch != '\t' && !ch.is_whitespace() && j < positions.len() {
                        Some(positions[j])
                    } else {
                        None
                    }
                });
                let end_x = content_x
                    .map(|x| x - space_gap)
                    .unwrap_or(after_x - space_gap)
                    .min(after_x - space_gap);
                let start_x = (before_x + head_gap).min(after_x);
                leaders.push(TabLeaderInfo {
                    start_x,
                    end_x: end_x.max(start_x),
                    fill_type,
                });
            }
            tab_idx += 1;
        }
    }
    if leaders.len() > 1 {
        let mut min_following_end = f64::INFINITY;
        for leader in leaders.iter_mut().rev() {
            if min_following_end.is_finite() && leader.end_x > min_following_end {
                leader.end_x = min_following_end.max(leader.start_x);
            }
            min_following_end = min_following_end.min(leader.end_x);
        }
    }
    leaders
}

// ── EmbeddedTextMeasurer ────────────────────────────────────────────

/// 내장 폰트 메트릭 기반 텍스트 측정기
///
/// font_metrics_data의 582개 폰트 메트릭을 사용하여 문자 폭을 측정한다.
/// 메트릭이 없는 폰트는 CJK=font_size, Latin=font_size×0.5 휴리스틱을 사용한다.
/// 모든 플랫폼에서 동일하게 동작한다 (WASM 포함).
/// [#2132] 공용 글자-워크 — Embedded/Wasm measurer 의 compute_char_positions 중복 소거.
/// 폭 산출원(char_px_raw)과 인라인 탭 divergent 경로(inline_tab_x)만 measurer 별 훅.
/// 나머지(특수문자, dash leader, 자간 클램프, 공백, 커스텀/기본 탭)는 1벌.
fn compute_char_positions_walk(
    text: &str,
    style: &TextStyle,
    include_hft_bold_tracking: bool,
    inline_tab_x: &dyn Fn(usize, f64, &[u16; 7], &[char], &[u8], &dyn Fn(usize) -> f64) -> f64,
) -> Vec<f64> {
    let (_, _, tab_w) = style_params(style);
    let chars: Vec<char> = text.chars().collect();
    let char_count = chars.len();
    let mut positions = Vec::with_capacity(char_count + 1);
    let mut x = 0.0;
    positions.push(x);

    let cluster_len = build_cluster_len(&chars);
    let has_custom_tabs = !style.tab_stops.is_empty() || style.auto_tab_right;

    let supplemental = super::super::supplemental_metrics::standalone_scalar_mask(text, style);
    let contextual = super::super::arabic_context::advances(&chars, style);
    let char_width = |i: usize| -> f64 {
        measure_scalar_advance(
            &chars,
            &cluster_len,
            i,
            style,
            supplemental.as_ref().is_some_and(|mask| mask[i]),
            if include_hft_bold_tracking {
                AdvancePurpose::Layout
            } else {
                AdvancePurpose::GlyphFit
            },
            contextual.as_ref().and_then(|widths| widths[i]),
        )
        .final_width_px
    };

    let mut tab_char_idx = 0usize; // inline_tabs 인덱스
    for i in 0..char_count {
        let c = chars[i];
        if cluster_len[i] == 0 {
            positions.push(x);
            continue;
        }
        if c == '\t' {
            if let Some(position) = style
                .auto_left_tab_position
                .filter(|position| *position > style.line_x_offset + x)
            {
                x = position - style.line_x_offset;
                tab_char_idx += 1;
                positions.push(x);
                continue;
            }
            // [#7170] 자리표(저장 폭 없음)는 저장값이 아니다 — 순번만 소비하고 아래
            // `TabDef` 기준 재계산으로 내려간다. 폭 0 을 결과 위치로 읽으면 탭이
            // 무폭이 된다(#1892).
            let stored_ext = style
                .inline_tabs
                .get(tab_char_idx)
                .filter(|ext| !crate::model::paragraph::tab_ext_is_placeholder(ext));
            if let Some(ext) = stored_ext {
                x = inline_tab_x(i, x, ext, &chars, &cluster_len, &char_width);
                tab_char_idx += 1;
            } else if has_custom_tabs {
                let has_more_tabs_after = chars[i + 1..].contains(&'\t');
                let abs_x = style.line_x_offset + x;
                let (tab_pos, tab_type, fill_type) = find_next_tab_stop(
                    abs_x,
                    &style.tab_stops,
                    tab_w,
                    style.auto_tab_right,
                    style.available_width,
                    style.text_start_offset,
                );
                let rel_tab = tab_pos - style.line_x_offset;
                match tab_type {
                    1 => {
                        // 오른쪽
                        let seg_start = if fill_type != 0 {
                            i + 1
                        } else {
                            let mut s = i + 1;
                            while s < chars.len() && chars[s] == ' ' && cluster_len[s] != 0 {
                                s += 1;
                            }
                            s
                        };
                        let seg_w = if !has_more_tabs_after {
                            style.right_tab_block_width_override.unwrap_or_else(|| {
                                measure_segment_from(&chars, &cluster_len, seg_start, &char_width)
                            })
                        } else {
                            measure_segment_from(&chars, &cluster_len, seg_start, &char_width)
                        };
                        x = (rel_tab - seg_w).max(x);
                    }
                    2 => {
                        // 가운데
                        let seg_w = measure_segment_from(&chars, &cluster_len, i + 1, &char_width);
                        x = (rel_tab - seg_w / 2.0).max(x);
                    }
                    _ => {
                        // 왼쪽(0), 소수점(3)
                        x = rel_tab.max(x);
                    }
                }
                tab_char_idx += 1;
            } else {
                // 기본 등간격 탭: 라인 절대 위치(line_x_offset + x) 기준으로 계산.
                let abs_x = style.line_x_offset + x;
                if tab_w > 0.0 {
                    let next_abs = ((abs_x / tab_w).floor() + 1.0) * tab_w;
                    x = (next_abs - style.line_x_offset).max(x);
                }
                tab_char_idx += 1;
            }
            positions.push(x);
            continue;
        }
        x += char_width(i);
        positions.push(x);
    }

    positions
}

pub struct EmbeddedTextMeasurer;

impl EmbeddedTextMeasurer {
    /// 반올림 없는 폭 — 본 구현 전체(사용자 탭 스톱·인라인 탭 ext 포함)를 그대로 쓰고
    /// 마지막 `round()` 만 하지 않는다.
    ///
    /// [#7254] `estimate_text_width` 는 이 값을 `round()` 해서 돌려준다. 곧 둘은 같은
    /// 계산이고 차이는 마지막 반올림 하나다. `estimate_text_width_unrounded` 와 혼동하지
    /// 말 것 — 그쪽은 줄바꿈 엔진 전용의 **다른 구현**이라 사용자 탭 스톱과 인라인 탭 ext
    /// 데이터를 읽지 않는다.
    fn estimate_text_width_exact(&self, text: &str, style: &TextStyle) -> f64 {
        match self.estimate_text_width_exact_with_storage(text, style, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn estimate_text_width_exact_with_storage<S: crate::storage::Storage>(
        &self,
        text: &str,
        style: &TextStyle,
        storage: &S,
    ) -> Result<f64, S::Error> {
        Ok({
            let (font_size, _, tab_w) = style_params(style);
            let chars: Vec<char> = storage.collect(text.chars())?;
            let cluster_len = build_cluster_len_with_storage(&chars, storage)?;
            let char_count = chars.len();
            let has_custom_tabs = !style.tab_stops.is_empty() || style.auto_tab_right;

            let supplemental =
                super::super::supplemental_metrics::standalone_scalar_mask_with_storage(
                    text, style, storage,
                )?;
            let contextual =
                super::super::arabic_context::advances_with_storage(&chars, style, storage)?;
            let char_width = |i: usize| -> f64 {
                measure_scalar_advance(
                    &chars,
                    &cluster_len,
                    i,
                    style,
                    supplemental.as_ref().is_some_and(|mask| mask[i]),
                    AdvancePurpose::Layout,
                    contextual.as_ref().and_then(|widths| widths[i]),
                )
                .final_width_px
            };

            let mut total = 0.0;
            let mut tab_char_idx = 0usize;
            for i in 0..char_count {
                let c = chars[i];
                if cluster_len[i] == 0 {
                    continue;
                }
                if c == '\t' {
                    if let Some(position) = style
                        .auto_left_tab_position
                        .filter(|position| *position > style.line_x_offset + total)
                    {
                        total = position - style.line_x_offset;
                        tab_char_idx += 1;
                        continue;
                    }
                    // 인라인 탭 (HWP tab_extended / HWPX 인라인 탭)
                    // NOTE: 네이티브 경로는 `tab_type = ext[2]` 전체 u16 해석을 유지.
                    // 기존 golden SVG (issue-147, issue-267) 가 이 "우연한 LEFT 폴백" 동작에
                    // 의존하고 있어, 이를 바꾸면 회귀 발생. WASM 경로만 inline_tab_type 사용.
                    // [Issue #630 Stage 4 검증] HWP5 의 `ext[0]` 가 이미 right-tab 결과 위치
                    // (= 우측 끝 - 한컴_seg_w) 로 저장되어 있어 LEFT fallback 이 인코딩 의도와
                    // 정합. RIGHT 정확 매치 시 seg_w 이중 차감 → ≈seg_w (≈112px) 좌측 이탈
                    // (aift p4 1-1 등 23/24 라인 모두 영향). 본 LEFT fallback 동작 유지.
                    // 자리표는 탭 순번만 보존한다. 글자 위치 계산과 같이 저장 폭이
                    // 없는 탭은 기본 정지로 내려가야 정렬에 쓰는 전체 폭도 일치한다.
                    let stored_ext = style
                        .inline_tabs
                        .get(tab_char_idx)
                        .filter(|ext| !crate::model::paragraph::tab_ext_is_placeholder(ext));
                    if let Some(ext) = stored_ext {
                        let tab_width_px = ext[0] as f64 * 96.0 / 7200.0;
                        let tab_type = ext[2];
                        let tab_target = total + tab_width_px;
                        // [Task #874] auto_tab_right 가 활성된 paragraph 에서 단일 tab 의
                        // 인라인 tab_extended 는 Hancom 의 right-tab 결과 위치(= 우측 끝 -
                        // 한컴_seg_w) 를 ext[0] 로 저장. 우리 폰트의 seg_w 와 다르면 좌측
                        // 이탈 발생 (shortcut.hwp pi=144 `Alt+Shift+C` 27 px 부족). auto_right
                        // 일 때는 우리 metric 기준 right-edge - our_seg_w 로 override.
                        let has_more_tabs_after = chars[i + 1..].contains(&'\t');
                        // [Task #874 #10] ext[2] high-byte 가 명시적 LEFT(1)/DECIMAL(4) 면
                        // auto_tab_right paragraph 라도 override 금지 — exam_math.hwp p7
                        // item 18 (Task #290) 의 inline LEFT tab 회귀 차단.
                        let inline_type_hi = ((tab_type >> 8) & 0xFF) as u8;
                        let inline_is_explicit_left = inline_type_hi == 1 || inline_type_hi == 4;
                        let override_to_right = style.auto_tab_right
                            && !has_more_tabs_after
                            && style.available_width > 0.0
                            && !inline_is_explicit_left;
                        if override_to_right {
                            // [Task #874 #2] lang split 로 post-tab 콘텐츠가 후속 run 으로
                            // 쪼개진 경우 (예: "F3→Alt+I" → "F3"/"→"/"Alt+I"), 현재 run 내부
                            // 측정만으로는 seg_w 가 부족. paragraph_layout 이 미리 합산한
                            // block_w override 가 있으면 그것을 사용.
                            let seg_w = style.right_tab_block_width_override.unwrap_or_else(|| {
                                measure_segment_from(&chars, &cluster_len, i + 1, &char_width)
                            });
                            // 자동 우측도 실제 명시적 정지를 소비한다.
                            total =
                                inline_right_tab::text_start(style, total, tab_target, seg_w, ext);
                        } else if inline_type_hi == 0
                            && !has_more_tabs_after
                            && (tab_suffix_is_ascii_page_number(&chars, i + 1)
                                || style.right_tab_block_width_override.is_some())
                        {
                            if let Some(target_rel) = right_leader_tab_target_rel(style) {
                                let seg_w =
                                    measure_segment_from(&chars, &cluster_len, i + 1, &char_width);
                                total = (target_rel - seg_w).max(total);
                            } else {
                                total = tab_target.max(total);
                            }
                        } else {
                            match tab_type {
                                _ if inline_type_hi == 2
                                    && (tab_type & 0xff) != 0
                                    && chars[i + 1..].iter().any(|ch| !ch.is_whitespace()) =>
                                {
                                    let seg_w = measure_segment_from(
                                        &chars,
                                        &cluster_len,
                                        i + 1,
                                        &char_width,
                                    );
                                    total = inline_right_tab::text_start(
                                        style, total, tab_target, seg_w, ext,
                                    );
                                }
                                1 => {
                                    let seg_w = measure_segment_from(
                                        &chars,
                                        &cluster_len,
                                        i + 1,
                                        &char_width,
                                    );
                                    total = (tab_target - seg_w).max(total);
                                }
                                2 => {
                                    let seg_w = measure_segment_from(
                                        &chars,
                                        &cluster_len,
                                        i + 1,
                                        &char_width,
                                    );
                                    total = (tab_target - seg_w / 2.0).max(total);
                                }
                                _ => {
                                    total = tab_target.max(total);
                                }
                            }
                        }
                        tab_char_idx += 1;
                    } else if has_custom_tabs {
                        let has_more_tabs_after = chars[i + 1..].contains(&'\t');
                        let abs_x = style.line_x_offset + total;
                        let (tab_pos, tab_type, _) = find_next_tab_stop(
                            abs_x,
                            &style.tab_stops,
                            tab_w,
                            style.auto_tab_right,
                            style.available_width,
                            style.text_start_offset,
                        );
                        let rel_tab = tab_pos - style.line_x_offset;
                        match tab_type {
                            1 => {
                                // 오른쪽
                                let seg_w = if !has_more_tabs_after {
                                    style.right_tab_block_width_override.unwrap_or_else(|| {
                                        measure_segment_from(
                                            &chars,
                                            &cluster_len,
                                            i + 1,
                                            &char_width,
                                        )
                                    })
                                } else {
                                    measure_segment_from(&chars, &cluster_len, i + 1, &char_width)
                                };
                                total = (rel_tab - seg_w).max(total);
                            }
                            2 => {
                                // 가운데
                                let seg_w =
                                    measure_segment_from(&chars, &cluster_len, i + 1, &char_width);
                                total = (rel_tab - seg_w / 2.0).max(total);
                            }
                            _ => {
                                // 왼쪽(0), 소수점(3) → 왼쪽과 동일 처리
                                total = rel_tab.max(total);
                            }
                        }
                        tab_char_idx += 1;
                    } else {
                        // 기본 등간격 탭: 라인 절대 위치(line_x_offset + total) 기준으로 계산
                        let abs_x = style.line_x_offset + total;
                        if tab_w > 0.0 {
                            let next_abs = ((abs_x / tab_w).floor() + 1.0) * tab_w;
                            total = (next_abs - style.line_x_offset).max(total);
                        }
                        tab_char_idx += 1;
                    }
                    continue;
                }
                if cluster_len[i] == 0 {
                    continue;
                }
                total += char_width(i);
            }
            total
        })
    }
}

impl TextMeasurer for EmbeddedTextMeasurer {
    fn estimate_text_width(&self, text: &str, style: &TextStyle) -> f64 {
        self.estimate_text_width_exact(text, style).round()
    }

    fn compute_char_positions(&self, text: &str, style: &TextStyle) -> Vec<f64> {
        self.compute_char_positions_with_hft_tracking(text, style, true)
    }
}

impl EmbeddedTextMeasurer {
    fn compute_char_positions_with_hft_tracking(
        &self,
        text: &str,
        style: &TextStyle,
        include_hft_bold_tracking: bool,
    ) -> Vec<f64> {
        // [#2132] 인라인 탭 divergent 경로 훅 — HWP5 raw ext 인코딩 legacy 해석 유지
        // (Issue #630 Stage 4/6, Task #874 계열 — 원본 무변경 이동).
        let inline_tab_x = |i: usize,
                            x_in: f64,
                            ext: &[u16; 7],
                            chars: &[char],
                            cluster_len: &[u8],
                            char_width: &dyn Fn(usize) -> f64|
         -> f64 {
            let mut x = x_in;
            let tab_width_px = ext[0] as f64 * 96.0 / 7200.0;
            let tab_type_raw = ext[2];
            let tab_target = x + tab_width_px;
            // [Task #874] 자동 우측의 후속 정렬 블록 폭을 사용한다.
            // 실제 정지는 측정과 같은 공통 선택 결과이며 문단 우단으로 가정하지 않는다.
            let has_more_tabs_after = chars[i + 1..].contains(&'\t');
            // [Task #874 #10] ext[2] high-byte 가 명시적 LEFT(1)/DECIMAL(4) 면
            // auto_tab_right paragraph 라도 override 금지 — exam_math.hwp p7
            // item 18 (Task #290) 의 inline LEFT tab 회귀 차단.
            let inline_type_hi = ((tab_type_raw >> 8) & 0xFF) as u8;
            let inline_is_explicit_left = inline_type_hi == 1 || inline_type_hi == 4;
            let override_to_right = style.auto_tab_right
                && !has_more_tabs_after
                && style.available_width > 0.0
                && !inline_is_explicit_left;
            // [Issue #630 Stage 6] HWP5 inline tab `ext[2]` 인코딩 = `(enum+1)<<8 | fill`
            // 이므로 high-byte 추출이 정확. 단, RIGHT(high-byte=2) + leader(fill≠0)
            // 의 경우 한컴 ext[0] 가 이미 "(우측 끝 - 한컴_seg_w)" 까지의 거리로
            // 저장 (Stage 4 검증).
            let body_right_legacy = if style.available_width > 0.0 {
                style.available_width - style.line_x_offset
            } else {
                f64::INFINITY
            };
            if override_to_right {
                // [Task #874 #2] lang split 후속 run 합산 override.
                let seg_w = if let Some(w) = style.right_tab_block_width_override {
                    w
                } else {
                    let seg_start = {
                        let mut s = i + 1;
                        while s < chars.len() && chars[s] == ' ' && cluster_len[s] != 0 {
                            s += 1;
                        }
                        s
                    };
                    measure_segment_from(&chars, &cluster_len, seg_start, &char_width)
                };
                // 측정과 같은 명시적/자동 정지를 소비한다. 문단 우단으로 덮어쓰지 않는다.
                x = inline_right_tab::text_start(style, x, tab_target, seg_w, ext);
            } else if inline_type_hi == 0
                && !has_more_tabs_after
                && (tab_suffix_is_ascii_page_number(&chars, i + 1)
                    || style.right_tab_block_width_override.is_some())
            {
                if let Some(target_rel) = right_leader_tab_target_rel(style) {
                    let seg_w = style.right_tab_block_width_override.unwrap_or_else(|| {
                        measure_segment_from(&chars, &cluster_len, i + 1, &char_width)
                    });
                    x = (target_rel - seg_w).max(x);
                } else {
                    x = tab_target.max(x);
                }
            } else {
                let high_byte = (tab_type_raw >> 8) & 0xFF;
                let fill_low = tab_type_raw & 0xFF;
                match (high_byte, tab_type_raw) {
                    (_, 1) => {
                        // 기존 raw 1 (LEFT 또는 잘못된 RIGHT 1) — 호환 유지
                        let seg_start = {
                            let mut s = i + 1;
                            while s < chars.len() && chars[s] == ' ' && cluster_len[s] != 0 {
                                s += 1;
                            }
                            s
                        };
                        let seg_w =
                            measure_segment_from(&chars, &cluster_len, seg_start, &char_width);
                        x = (tab_target - seg_w).max(x);
                    }
                    (_, 2) => {
                        // 기존 raw 2 — 호환 유지
                        let seg_w = measure_segment_from(&chars, &cluster_len, i + 1, &char_width);
                        x = (tab_target - seg_w / 2.0).max(x);
                    }
                    (2, _) if fill_low != 0 => {
                        // 명시적 RIGHT 정지와 자동 우측 탭은 같은 계약이 아니다.
                        // 측정과 같은 정지를 사용하고, 다음 런의 내용은 pending
                        // 정렬 단위가 실제 폭을 확정할 때 처리한다.
                        let seg_start_skipped = {
                            let mut s = i + 1;
                            while s < chars.len() && chars[s] == ' ' && cluster_len[s] != 0 {
                                s += 1;
                            }
                            s
                        };
                        let has_content_after = seg_start_skipped < chars.len();
                        if has_content_after {
                            let seg_w_full =
                                measure_segment_from(&chars, &cluster_len, i + 1, &char_width);
                            x = inline_right_tab::text_start(style, x, tab_target, seg_w_full, ext);
                        } else {
                            let seg_w = measure_segment_from(
                                &chars,
                                &cluster_len,
                                seg_start_skipped,
                                &char_width,
                            );
                            x = (body_right_legacy - seg_w).max(x);
                        }
                    }
                    // [#5872] leader 없는 RIGHT 탭이 **줄 중간**에 있으면 그것은
                    // 쪽번호 정렬 탭이 아니라 줄 앞머리의 정렬 탭이다(목차 개요번호:
                    // `\tI.\t총 칙\t 1`). 뒤에 탭이 더 있는데도 본문 우측 끝으로
                    // 끌어가면 로마숫자가 쪽번호 자리에 겹친다(113424 6쪽 7줄:
                    // I@709.3 ↔ 한글 I@101.0). 한컴이 저장한 `width` 는 정렬을 이미
                    // 마친 전진 거리이므로 그대로 쓰면 좌표가 재현된다
                    // (본문 좌단 75.6 + 1911HU/25.5px = 101.1 ↔ 한글 101.0).
                    // 줄 끝의 RIGHT 탭(뒤에 탭 없음)은 종전대로 우측 끝 정렬.
                    (2, _) if has_more_tabs_after => {
                        x = tab_target.max(x);
                    }
                    (2, _) => {
                        // RIGHT 인라인 탭 (no leader): 한컴 metrics 차이 흡수.
                        let seg_start = {
                            let mut s = i + 1;
                            while s < chars.len() && chars[s] == ' ' && cluster_len[s] != 0 {
                                s += 1;
                            }
                            s
                        };
                        let seg_w =
                            measure_segment_from(&chars, &cluster_len, seg_start, &char_width);
                        x = (body_right_legacy - seg_w).max(x);
                    }
                    _ => {
                        x = tab_target.max(x);
                    }
                }
            }
            x
        };
        compute_char_positions_walk(text, style, include_hft_bold_tracking, &inline_tab_x)
    }
}

// ── 기본 측정기 선택 ────────────────────────────────────────────────
//
// native/WASM 공통으로 EmbeddedTextMeasurer 를 사용한다. 종전 WASM 전용
// WasmTextMeasurer 는 폴백 사다리 비대칭으로 native 와 SVG 좌표가 발산해
// 제거했다 (#4046). native↔WASM byte 패리티는
// scripts/svg_native_wasm_diff.mjs 로 검증한다.

fn default_measurer() -> EmbeddedTextMeasurer {
    EmbeddedTextMeasurer
}

// ── 스타일 변환 ─────────────────────────────────────────────────────

pub(crate) fn resolved_to_text_style(styles: &ResolvedStyleSet, id: u32, lang: usize) -> TextStyle {
    match try_resolved_to_text_style(
        styles,
        id,
        lang,
        &crate::renderer::style_resolver::storage::Unbounded,
    ) {
        Ok(style) => style,
        Err(never) => match never {},
    }
}

fn try_original_metric_family<S: crate::renderer::style_resolver::storage::Storage>(
    face: Option<&str>,
    storage: &S,
) -> Result<Option<std::sync::Arc<String>>, S::Error> {
    face.map(|face| {
        storage.bytes(2 * std::mem::size_of::<usize>() + std::mem::size_of::<String>())?;
        Ok(std::sync::Arc::new(storage.string(face)?))
    })
    .transpose()
}

pub(crate) fn try_resolved_to_text_style<S: crate::renderer::style_resolver::storage::Storage>(
    styles: &ResolvedStyleSet,
    char_style_id: u32,
    lang_index: usize,
    storage: &S,
) -> Result<TextStyle, S::Error> {
    try_char_style_to_text_style(
        styles,
        styles.char_styles.get(char_style_id as usize),
        char_style_id,
        lang_index,
        storage,
    )
}

/// `char_style_id` 자리의 글자 모양을 `char_style` 로 바꿔 [`resolved_to_text_style`] 처럼 해소한다.
/// 기준 크기 0 인 번호 글자 모양을 본문 크기로 다시 해소한 값처럼, 문서 목록에 없는 해소 값에 쓴다.
pub(crate) fn char_style_to_text_style(
    styles: &ResolvedStyleSet,
    char_style: &ResolvedCharStyle,
    char_style_id: u32,
    lang_index: usize,
) -> TextStyle {
    match try_char_style_to_text_style(
        styles,
        Some(char_style),
        char_style_id,
        lang_index,
        &crate::renderer::style_resolver::storage::Unbounded,
    ) {
        Ok(style) => style,
        Err(never) => match never {},
    }
}

fn try_char_style_to_text_style<S: crate::renderer::style_resolver::storage::Storage>(
    styles: &ResolvedStyleSet,
    char_style: Option<&ResolvedCharStyle>,
    char_style_id: u32,
    lang_index: usize,
    storage: &S,
) -> Result<TextStyle, S::Error> {
    if let Some(cs) = char_style {
        // 한/글은 가운데 선과 취소선이 겹치면 가운데 선 한 줄만 그린다.
        // #10416 원본과 편집 속성은 그대로 두고 공통 표시 단계에서만 투영한다.
        use crate::model::style::UnderlineType;
        let (underline, strikethrough, strike_shape, strike_color) =
            if cs.underline == UnderlineType::Center {
                (
                    UnderlineType::None,
                    true,
                    cs.underline_shape,
                    cs.underline_color,
                )
            } else {
                (
                    cs.underline,
                    cs.strikethrough,
                    cs.strike_shape,
                    cs.strike_color,
                )
            };
        // 본문 슬롯과 구두점을 재는 영문 슬롯이 각자 선언한 글꼴로 같은 조건을 판정한다.
        let hanyang_fallback_ink = |lang: usize| {
            cs.hanyang_fallback_ink.get(lang).copied().unwrap_or(false)
                && !styles.hangul2024_layout
                && !styles.has_exact_font_source(char_style_id, lang)
        };
        Ok(TextStyle {
            print_ink_font_size: None,
            script_metrics: styles.script_metrics,
            native_pua_metrics: (!styles.has_exact_font_source(char_style_id, lang_index))
                .then(|| {
                    styles.native_pua_fonts.get_for_source(
                        cs.font_family_for_lang(lang_index),
                        cs.bold,
                        cs.italic,
                        cs.source_ttf_for_lang(lang_index),
                    )
                })
                .flatten(),
            native_otf_metrics: (!styles.has_exact_font_source(char_style_id, lang_index)
                && styles.allows_native_otf_metrics(char_style_id, lang_index))
            .then(|| {
                styles.native_pua_fonts.get_otf_for_source(
                    cs.font_family_for_lang(lang_index),
                    cs.bold,
                    cs.italic,
                    styles.native_otf_metrics_source_ttf(char_style_id, lang_index),
                )
            })
            .flatten(),
            bidi_layout: None,
            emphasis_skip_first_cluster: false,
            top_underline_font_size: None,
            top_underline_phase: None,
            underline_line_descent: None,
            fixed_glyph_advances: false,
            source_font_is_hft: cs.source_hft_for_lang(lang_index),
            hft_symbol_program: cs
                .font_families_hft_symbol_program
                .get(lang_index)
                .copied()
                .unwrap_or_default(),
            source_font_is_ttf: cs.source_ttf_for_lang(lang_index),
            // 한글 슬롯에 휴먼명조 원본 프로그램을 확정한 글자 모양은 대체 인쇄가 아니므로
            // 이름이 달라도 영문 슬롯의 원본 전진을 유지한다. 한양신명조의 HFT 메트릭
            // 이름은 선언만으로도 붙으므로 원본 프로그램을 확정한 근거로 쓰지 않는다.
            source_latin_slot_differs: cs.metric_face_for_lang(0)
                != Some(crate::renderer::legacy_font_advances::HUMAN_HFT_METRIC_FACE)
                && cs
                    .original_glyph_metric_face_for_lang(1)
                    .unwrap_or_else(|| css_primary_face(cs.font_family_for_lang(1)))
                    != cs
                        .original_glyph_metric_face_for_lang(0)
                        .unwrap_or_else(|| css_primary_face(cs.font_family_for_lang(0))),
            fallback_heavy_face: cs
                .fallback_heavy_faces
                .get(lang_index)
                .copied()
                .unwrap_or(false),
            replay_hangul_bold: lang_index == 0 && cs.replay_hangul_bold,
            // 원본 굵기 전진의 확인에는 공급 프로그램의 신원만 필요하다.
            // 표시용 치환에 자연 폭을 허용하지 않은 슬롯도 전진 확인은 같은 프로그램을 쓴다.
            h2gtrm_faux_bold_tracking: cs.requests_h2gtrm_bold_tracking(lang_index)
                && !styles.has_exact_font_source(char_style_id, lang_index)
                && styles
                    .native_pua_fonts
                    .get_otf_for_source(
                        cs.font_family_for_lang(lang_index),
                        cs.bold,
                        cs.italic,
                        true,
                    )
                    .is_some_and(|font| font.uses_h2gtrm_faux_bold()),
            selected_primary_font_program: cs
                .font_families_primary_program
                .get(lang_index)
                .copied()
                .flatten(),
            source_verified_hft_bold_tracking: cs.verified_hft_bold_tracking_for_lang(lang_index),
            source_hwp3_hft_bold: (styles.hwp3_variant || styles.source_hwp3_native)
                && cs.source_hft_for_lang(lang_index),
            hanyang_fallback_ink: hanyang_fallback_ink(lang_index),
            hangul2024_layout: styles.hangul2024_layout,
            legacy_hft_symbol_point: styles.legacy_hft_symbol_point && lang_index == 5,
            preserve_hwp2007_hft_round_marker: styles.preserve_hwp2007_hft_round_marker
                && lang_index == 5,
            modern_hft_triangle_advance: styles.modern_hft_triangle_advance
                && !styles.has_exact_font_source(char_style_id, lang_index),
            hft_print_frame: cs.hft_print_frame_for_lang(lang_index),
            print_text_device_frame: cs.print_text_device_frame_for_lang(lang_index),
            source_dc_frame: cs
                .font_families_source_dc_frame
                .get(lang_index)
                .copied()
                .unwrap_or(cs.font_families_source_dc_frame[0]),
            preserve_glyph_ink: cs
                .font_families_preserve_glyph_ink
                .get(lang_index)
                .copied()
                .unwrap_or(false),
            natural_program_metrics: cs
                .font_families_natural_program_metrics
                .get(lang_index)
                .copied()
                .unwrap_or(false),
            latin_decimal_halfwidth: lang_index == 1 && cs.latin_decimal_halfwidth,
            isolated_jamo_font: styles.isolated_jamo_font.or_else(|| {
                matches!(
                    cs.font_family_for_lang(lang_index)
                        .split(',')
                        .next()
                        .map(str::trim),
                    Some("HCR Dotum" | "HCRDotum" | "함초롬돋움")
                )
                .then_some(crate::renderer::IsolatedJamoFont::HcrDotum)
            }),
            font_family: storage.string(cs.font_family_for_lang(lang_index))?,
            supplemental_metrics: styles.supplemental_metrics.clone(),
            space_compression: None,
            font_metric_trusted: cs.font_metric_trusted_for_lang(lang_index),
            glyph_fallback_advance_explicit: cs
                .glyph_fallback_advance_explicit_for_lang(lang_index),
            latin_slot_gulim_supply: lang_index != 1
                && matches!(
                    css_primary_face(cs.font_family_for_lang(1)),
                    "Gulim" | "굴림"
                ),
            hangul_declares_batang_substitute: cs.hangul_declares_batang_substitute,
            early_batang_bullet: lang_index == 5 && cs.early_batang_bullet,
            // [#7391] 폭만 선언 face 의 표로 되돌린다. 표시 글꼴(`font_family`)은 그대로다.
            metric_font_family: cs
                .metric_face_for_lang(lang_index)
                .map(|face| storage.string(face))
                .transpose()?,
            original_glyph_metric_family: try_original_metric_family(
                cs.original_glyph_metric_face_for_lang(lang_index),
                storage,
            )?,
            // [#7387] 공백은 run 의 언어 슬롯과 무관하게 영문 슬롯 글꼴이 정한다.
            font_space_em: cs.font_space_em.or_else(|| {
                // 정적 공백 계약이 없을 때도 원본 useFontSpace 선언을 잃지 않는다.
                // 실제 선택한 동일 프로그램만 해소하며 generic fallback을 재지정하지 않는다.
                if !styles
                    .source_char_shapes
                    .get(char_style_id as usize)?
                    .use_font_space
                {
                    return None;
                }
                let identity = cs.font_families_primary_program.get(1).copied().flatten()?;
                styles
                    .native_pua_fonts
                    .get_otf_for_source(
                        cs.font_family_for_lang(1),
                        cs.bold,
                        cs.italic,
                        styles.native_otf_metrics_source_ttf(char_style_id, 1),
                    )?
                    .selected_program_space_advance_em(&identity)
            }),
            inherited_half_space_em: false,
            layout_half_space: false,
            layout_half_space_em: {
                let effective_ratio = |ratio: f64| if ratio > 0.0 { ratio } else { 1.0 };
                let current_em = cs.font_size_for_lang(lang_index)
                    * effective_ratio(cs.ratio_for_lang(lang_index));
                let source_em = cs.font_size_for_lang(0) * effective_ratio(cs.ratio_for_lang(0));
                (current_em > 0.0 && source_em.is_finite() && source_em >= 0.0)
                    .then(|| 0.5 * source_em / current_em)
            },
            regenerated_font_metrics: false,
            literal_figure_space: false,
            literal_soft_hyphen: false,
            literal_figure_space_em: None,
            literal_nb_space_em: None,
            unpaired_low_surrogate: false,
            hft_hangul_face: styles.hft_ascii_halfwidth && cs.hft_hangul_face_for_lang(lang_index),
            hft_font_face: cs.hft_hangul_face_for_lang(lang_index),
            hft_fullwidth_dot: cs.hft_fullwidth_dot_for_lang(lang_index),
            batang_substitute: cs
                .batang_substitutes
                .get(lang_index)
                .copied()
                .unwrap_or_default(),
            font_size: cs.font_size_for_lang(lang_index),
            resolved_font_size: true,
            font_position: (cs.font_position_for_lang(lang_index) != 0)
                .then(|| cs.font_position_for_lang(lang_index)),
            color: cs.text_color,
            bold: cs.bold,
            italic: cs.italic,
            underline,
            strikethrough,
            kerning: cs.kerning,
            // 단일 출처: 줄 나눔 고속 경로(resolved_letter_spacing)도 같은 글자 모양의
            // `letter_spacing_for_lang` 을 읽는다. 두 경로 동등성 시험(구
            // letter_spacing_matches_full_style_resolution)을 이 공유가 구조적으로 대체한다.
            letter_spacing: cs.letter_spacing_for_lang(lang_index),
            ratio: cs.ratio_for_lang(lang_index),
            default_tab_width: 0.0,
            tab_stops: Vec::new(),
            auto_tab_right: false,
            auto_left_tab_position: None,
            available_width: 0.0,
            line_x_offset: 0.0,
            text_start_offset: 0.0,
            right_tab_block_width_override: None,
            tab_leaders: Vec::new(),
            inline_tabs: Vec::new(),
            extra_word_spacing: 0.0,
            unjustified_leading_spaces: 0,
            extra_char_spacing: 0.0,
            cell_advance_scale: None,
            extra_dash_advance: 0.0,
            text_paint: cs.text_paint,
            outline_type: cs.outline_type,
            shadow_type: cs.shadow_type,
            shadow_offset_percent: Some([cs.shadow_offset_x, cs.shadow_offset_y]),
            continuous_shadow: None,
            shadow_color: cs.shadow_color,
            shadow_offset_x: cs.font_size * cs.shadow_offset_x as f64 / 100.0,
            shadow_offset_y: cs.font_size * cs.shadow_offset_y as f64 / 100.0,
            emboss: cs.emboss,
            engrave: cs.engrave,
            superscript: cs.superscript,
            subscript: cs.subscript,
            emphasis_dot: cs.emphasis_dot,
            underline_shape: cs.underline_shape,
            strike_shape,
            underline_color: cs.underline_color,
            strike_color,
            shade_color: cs.shade_color,
            // [#7418] 한글 등 영문 외 슬롯 run 에서 ASCII 구두점은 영문 슬롯 메트릭으로 잰다.
            ascii_punct_latin: (lang_index != 1 && cs.ascii_punct_latin_slot)
                .then(|| {
                    storage.bytes(std::mem::size_of::<crate::renderer::LatinSlotMetrics>())?;
                    Ok(Box::new(crate::renderer::LatinSlotMetrics {
                        font_family: storage.string(cs.font_family_for_lang(1))?,
                        native_otf_metrics: (!styles.has_exact_font_source(char_style_id, 1)
                            && styles.allows_native_otf_metrics(char_style_id, 1))
                        .then(|| {
                            styles.native_pua_fonts.get_otf_for_source(
                                cs.font_family_for_lang(1),
                                cs.bold,
                                cs.italic,
                                styles.native_otf_metrics_source_ttf(char_style_id, 1),
                            )
                        })
                        .flatten(),
                        metric_font_family: cs
                            .metric_face_for_lang(1)
                            .map(|face| storage.string(face))
                            .transpose()?,
                        original_glyph_metric_family: try_original_metric_family(
                            cs.original_glyph_metric_face_for_lang(1),
                            storage,
                        )?,
                        font_metric_trusted: cs.font_metric_trusted_for_lang(1),
                        source_font_is_hft: cs.source_hft_for_lang(1),
                        source_font_is_ttf: cs.source_ttf_for_lang(1),
                        selected_primary_font_program: cs
                            .font_families_primary_program
                            .get(1)
                            .copied()
                            .flatten(),
                        source_verified_hft_bold_tracking: cs
                            .verified_hft_bold_tracking_for_lang(1),
                        hanyang_fallback_ink: hanyang_fallback_ink(1),
                        letter_spacing: cs.letter_spacing_for_lang(1),
                        ratio: cs.ratio_for_lang(1),
                    }))
                })
                .transpose()?,
        })
    } else {
        Ok(TextStyle::default())
    }
}

/// `resolved_to_text_style(..).letter_spacing` 와 같은 값을 `TextStyle` 을 만들지 않고 읽는다.
///
/// [#5678] 줄 나눔이 문단의 **글자마다** 자간을 필요로 하는데, 종전에는 그때마다
/// `resolved_to_text_style` 을 불러 `String` 하나와 `Vec` 셋을 포함한 `TextStyle` 을
/// 통째로 만들었다 — 대부분의 문서에서 `0.0` 인 `f64` 하나를 읽으려고.
///
/// 두 경로가 같은 값을 낸다는 것은 `letter_spacing_matches_full_style_resolution` 이 잡는다.
pub(crate) fn resolved_letter_spacing(
    styles: &ResolvedStyleSet,
    char_style_id: u32,
    lang_index: usize,
) -> f64 {
    styles
        .char_styles
        .get(char_style_id as usize)
        .map(|cs| cs.letter_spacing_for_lang(lang_index))
        // 스타일이 없을 때의 값은 위 함수의 `TextStyle::default()` 갈래와 같아야 한다.
        .unwrap_or_else(|| TextStyle::default().letter_spacing)
}

// ── 내장 폰트 메트릭 측정 ───────────────────────────────────────────

/// 폰트가 고정폭(monospace)인지 판정한다.
///
/// Basic Latin (U+0021~U+007E) 의 0 이 아닌 글자폭이 모두 동일하면 monospace.
/// 돋움체/바탕체/굴림체 등 한컴 고정폭 폰트는 `·` 를 포함한 모든 글리프가
/// em_size 폭을 가지므로, U+00B7 의 `.notdef` 위장값 가드에서 이들을 제외해
/// 전각 측정을 보존하기 위함이다 (Issue #630, aift 목차 right-tab 정합).
fn is_monospace_metric(metric: &font_metrics_data::FontMetric) -> bool {
    let mut common: Option<u16> = None;
    let mut count = 0u32;
    for range in metric.latin_ranges {
        if range.start > 0x007E || range.end < 0x0021 {
            continue;
        }
        for (i, &w) in range.widths.iter().enumerate() {
            let code = range.start + i as u32;
            if !(0x0021..=0x007E).contains(&code) || w == 0 {
                continue;
            }
            count += 1;
            match common {
                None => common = Some(w),
                Some(cw) if cw != w => return false,
                _ => {}
            }
        }
    }
    // 표본이 충분할 때만 monospace 로 판정 (Latin 글리프가 거의 없는 폰트 오판 방지).
    count >= 16
}

/// [#7092] Latin-1 보충(U+00A0~U+00FF) 표가 **폭 정보를 담지 못한 표**인지 판정한다.
///
/// 메트릭 DB 는 글리프가 없는 글자를 0 으로 적으므로, 보통은 `em_size` 값도 실제
/// 전진폭이다. 다만 표의 값이 **0 과 `em_size` 뿐**이면 글자별 폭을 재지 못한 채 채운
/// 표라 em 을 근거로 쓸 수 없다. 메트릭 DB 570종 중 이 꼴은 20종(휴먼·안상수 계열)이다.
fn latin1_table_is_uninformative(metric: &font_metrics_data::FontMetric) -> bool {
    let mut seen = 0u32;
    for range in metric.latin_ranges {
        if range.start > 0x00FF || range.end < 0x00A0 {
            continue;
        }
        for (i, &w) in range.widths.iter().enumerate() {
            let code = range.start + i as u32;
            if !(0x00A0..=0x00FF).contains(&code) {
                continue;
            }
            seen += 1;
            if w != 0 && w != metric.em_size {
                return false;
            }
        }
    }
    // 표본이 없으면 판단 근거가 없다 — 종전 동작(좁힘 유지)을 택한다.
    seen > 0
}

/// 요청 폰트의 내장 메트릭 DB 등록 여부.
///
/// `compute_char_positions` 의 advance 가 실제 글리프 폭(메트릭 DB)에서
/// 나온 값인지, 아니면 DB 미등록 폰트의 휴리스틱 폴백(`font_size * 0.5`
/// 등)인지 구분하는 데 쓴다. WASM 캔버스 렌더러는 메트릭이 없는(=브라우저
/// 대체 폰트로 치환되는) 폰트에 대해 글리프별 가로 스케일링(per-glyph
/// x-scale)을 적용하면 안 된다 — 치환 폰트의 실제 advance 와 어긋나
/// l/i/t 같은 좁은 글리프가 과도하게 늘어나기 때문이다 (한컴 바겐세일 M
/// → Pretendard 치환 시 Vocabulary 열 왜곡).
pub(crate) fn font_family_has_metrics(font_family: &str, bold: bool, italic: bool) -> bool {
    let primary_name = font_family.split(',').next().unwrap_or(font_family).trim();
    font_metrics_data::find_metric(primary_name, bold, italic).is_some()
}

/// 내장 폰트 메트릭으로 문자 폭 측정 (em 단위 → px 변환)
///
/// 내장 메트릭이 있으면 JS 브릿지 호출 없이 즉시 반환.
/// 없으면 None을 반환하여 폴백 경로를 사용하게 한다.
fn quantize_hwp_px(px: f64) -> f64 {
    let hwp = (px * 75.0) as i32;
    hwp as f64 / 75.0
}

/// [#7390] `KoPubDotum` 기본 라틴 문자(U+0020~U+007E) 전진폭, 1000em 기준.
///
/// KOPUS 배포본 `ttfs/kopub/KoPubDotum-{Light,Medium,Bold}.ttf` 의 `cmap`+`hmtx` 직독.
/// 굵기 3종이 완전히 같아 한 벌만 둔다. 공백(첫 항목 290)은 일반 측정에서 **쓰지 않는다** —
/// 아래 `kopub_char_advance_em` 의 반각 갈래가 먼저 반환한다. `use_font_space` 가 켜진 run 만
/// [`kopub_declared_space_em`] 으로 이 값을 읽는다(#7387).
static KOPUB_DOTUM_LATIN_0: [u16; 95] = [
    290, 300, 320, 590, 590, 874, 706, 180, 310, 310, 446, 590, 300, 570, 300, 446, 563, 563, 563,
    563, 563, 563, 563, 563, 563, 563, 316, 316, 425, 590, 425, 486, 882, 662, 664, 664, 713, 609,
    555, 712, 718, 283, 500, 609, 555, 872, 718, 758, 609, 758, 664, 601, 555, 718, 621, 990, 609,
    609, 555, 310, 446, 310, 434, 490, 291, 506, 562, 506, 562, 562, 341, 562, 562, 232, 232, 506,
    232, 891, 562, 549, 562, 562, 341, 506, 341, 562, 504, 802, 506, 504, 451, 310, 386, 310, 527,
];

/// 저장 줄의 재구성에 사용할 수 있는 실제 원본 전진 표인가.
/// KoPub Dotum Light의 전진은 독립 Print와 TTF에서 확인했다(#7765).
/// 맑은 고딕 regular도 원 TTF의 cmap·hmtx와 정적 표를 대조했다.
/// 글꼴의 모든 문자를 인증하지 않으며 검증된 범위만 별도로 확인한다.
pub(crate) fn verified_source_projection_face(face: &str, bold: bool, italic: bool) -> bool {
    let face = face.trim();
    !bold
        && !italic
        && (matches!(face, "KoPub돋움체 Light" | "KoPubDotum Light" | "KoPub Dotum Light")
            // 같은 Light 프로그램의 설치 조회 이름도 동일한 검증 범위를 쓴다.
            // Medium/Bold·World와 계열 이름만 같은 프로그램은 인증하지 않는다.
            || super::super::installed_font_program_aliases("KoPub돋움체 Light").contains(&face)
            || matches!(face, "맑은 고딕" | "Malgun Gothic"))
}

fn verified_source_projection_character(face: &str, ch: char) -> bool {
    (' '..='~').contains(&ch)
        || ('가'..='힣').contains(&ch)
        || (!matches!(face.trim(), "맑은 고딕" | "Malgun Gothic")
            && super::kopub_symbol_metrics::advance_em(true, false, ch).is_some())
}

pub(crate) fn verified_source_projection_text(
    face: &str,
    bold: bool,
    italic: bool,
    text: &str,
) -> bool {
    verified_source_projection_face(face, bold, italic)
        && text
            .chars()
            .all(|ch| verified_source_projection_character(face, ch))
}

/// 원 프로그램의 확인된 결측을 같은 선언 체인의 실제 폭 공급자가 해소한 경우다.
/// 부분 폭 표의 누락이나 일반 OS 폴백만으로 문단 전체를 인증하지 않는다.
pub(crate) fn verified_source_projection_text_with_fallback(style: &TextStyle, text: &str) -> bool {
    let primary = css_primary_face(&style.font_family);
    if style.source_font_is_hft
        || !verified_source_projection_face(primary, style.bold, style.italic)
    {
        return false;
    }
    text.chars().all(|ch| {
        if verified_source_projection_character(primary, ch) {
            return true;
        }
        if font_metrics_data::verified_named_program_has_glyph(
            primary,
            style.bold,
            style.italic,
            ch,
        ) != Some(false)
        {
            return false;
        }
        let decision = char_width_decision(&[ch], &[1], 0, style, false);
        if decision.width_source != "declaredGlyphFallbackMetric"
            || decision.character_match != "hit"
        {
            return false;
        }
        let Some(supplier) = decision.metric else {
            return false;
        };
        style
            .font_family
            .split(',')
            .map(str::trim)
            .filter(|family| !family.is_empty())
            .skip(1)
            .any(|family| {
                font_metrics_data::find_metric(family, style.bold, style.italic)
                    .is_some_and(|found| found.metric.name == supplier.metric.name)
            })
    })
}

/// [#7390] `KoPubBatang` 기본 라틴 문자 전진폭. 위와 같은 출처·같은 규약이다.
static KOPUB_BATANG_LATIN_0: [u16; 95] = [
    312, 312, 312, 573, 573, 745, 789, 312, 312, 312, 419, 648, 312, 503, 312, 468, 573, 573, 573,
    573, 573, 573, 573, 573, 573, 573, 312, 312, 484, 556, 484, 468, 834, 668, 640, 708, 770, 590,
    554, 768, 770, 352, 358, 746, 552, 874, 778, 812, 612, 816, 672, 532, 652, 740, 686, 954, 708,
    706, 638, 312, 468, 312, 477, 540, 312, 558, 606, 536, 592, 548, 360, 548, 624, 324, 282, 564,
    288, 900, 612, 612, 632, 596, 416, 432, 350, 604, 506, 772, 588, 516, 476, 312, 468, 312, 648,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum KoPubFamily {
    Dotum,
    Batang,
    WorldDotum,
    WorldBatang,
}

impl KoPubFamily {
    /// `KoPubWorld돋움체`/`KoPubWorld바탕체` 는 같은 KOPUS 계열의 개정판으로, 글리프
    /// 전진폭이 KoPub 과 같다. 정본 `pdf/hwpx/hancom-hwp/[2027] 온새미로 1 본교재-hwp-2020.pdf`
    /// 에 내장된 `KoPubWorldBatangLight`·`KoPubWorldDotumLight` 서브셋의 CIDFont `/W`
    /// 를 직독하면 한글 936 · 872, 문장부호 312 · 290, 숫자 573 · 563 등 아래 KoPub
    /// 표와 같은 값만 나온다. 이 이름을 KoPub 으로 읽지 못하면 일반 메트릭 폴백으로
    /// 한글을 0.953em·공백을 0.457em 으로 재서(정본 0.936·0.5), 그 문서 pi=143 처럼
    /// 한/글이 한 줄에 담는 줄을 둘로 끊는다.
    fn from_primary(primary_name: &str) -> Option<Self> {
        // 글자마다 불리므로 이름 판정은 최근 글꼴 이름 몇 개에 대해 한 번만 한다.
        const RECENT: usize = 8;
        thread_local! {
            static RECENT_NAMES: std::cell::RefCell<Vec<(Box<str>, Option<KoPubFamily>)>> =
                const { std::cell::RefCell::new(Vec::new()) };
        }
        RECENT_NAMES.with(|recent| {
            let mut recent = recent.borrow_mut();
            if let Some((_, family)) = recent.iter().find(|(name, _)| **name == *primary_name) {
                return *family;
            }
            let family = Self::classify(primary_name);
            if recent.len() >= RECENT {
                recent.remove(0);
            }
            recent.push((primary_name.into(), family));
            family
        })
    }

    fn classify(primary_name: &str) -> Option<Self> {
        let lower = primary_name.to_lowercase().replace(' ', "");
        // World 배포본은 이름을 달리하지만 독립 Print의 cmap/hmtx와 설치
        // 프로그램의 윤곽·전진이 같다. 바탕 한글은 반올림한0.94 대신936/1000이다.
        if primary_name.contains("KoPubWorld바탕체")
            || lower.contains("kopubworld batang")
            || lower.contains("kopubworldbatang")
        {
            Some(Self::WorldBatang)
        } else if primary_name.contains("KoPubWorld돋움체")
            || lower.contains("kopubworld dotum")
            || lower.contains("kopubworlddotum")
        {
            Some(Self::WorldDotum)
        } else if primary_name.contains("KoPub돋움체") || lower.contains("kopubdotum") {
            Some(Self::Dotum)
        } else if primary_name.contains("KoPub바탕체")
            || primary_name.contains("KoPubWorld바탕체")
            || lower.contains("kopubbatang")
            || lower.contains("kopubworldbatang")
        {
            Some(Self::Batang)
        } else {
            None
        }
    }

    /// 기본 라틴 문자(U+0020~U+007E) 전진폭 표, 1000em 기준.
    fn latin_table(self) -> &'static [u16; 95] {
        match self {
            Self::Dotum | Self::WorldDotum => &KOPUB_DOTUM_LATIN_0,
            Self::Batang | Self::WorldBatang => &KOPUB_BATANG_LATIN_0,
        }
    }
}

/// [#7387] KoPub 계열 face 가 **선언한** 공백 글리프 전진폭(em).
///
/// `use_font_space` 가 켜진 run 의 영문 슬롯이 KoPub 일 때만 쓴다. 메트릭 DB 에는
/// KoPub 이 없어(전용 표가 따로 있다) DB 만 보던 공백폭 해석이 `None` 을 내고 반각으로
/// 남았다. 정본 `pdf/2025 행정업무운영 편람(최종)-2020-kopub.pdf`(KoPub 서브셋 내장)의
/// `useFontSpace=1` run 이 이 값을 말한다 — 연속 공백 덩어리만 잰 값:
///
/// ```text
///   charPr 894  영문 KoPub바탕체 Light 8pt   378쪽  n=23 덩어리  0.306 em  (/Widths 312)
///   charPr 874  영문 KoPub돋움체 Light 10pt  377쪽  n=9  덩어리  0.289 em  (/Widths 290)
///   같은 쪽 useFontSpace=0 KoPub run                      0.49~0.50 em (반각)
/// ```
pub(crate) fn kopub_declared_space_em(primary_name: &str) -> Option<f64> {
    KoPubFamily::from_primary(primary_name)
        .map(|family| f64::from(family.latin_table()[0]) / 1000.0)
}

fn kopub_char_advance_em(primary_name: &str, bold: bool, c: char) -> Option<f64> {
    let family = KoPubFamily::from_primary(primary_name)?;
    // KoPub 전용 전각 표가 공통 반각 판정(#6023)을 가리지 않아야 한다.
    // ｢｣ 등은 한컴 Print에서도 반각이며, 해당 글리프는 실제 메트릭 조회와
    // 공통 Unicode 반각 폴백에 맡긴다. 전각 ASCII/CJK 폭 표는 그대로 쓴다.
    if is_unicode_halfwidth_form(c) {
        return None;
    }

    // [#7390] 공백은 표가 아니라 **반각**이다. 글꼴의 `hmtx`/`/Widths` 는 KoPubDotum
    // 290 · KoPubBatang 312 이지만 한/글은 그 값으로 전진시키지 않는다. 정본
    // `pdf/issue2006/1790387_prep_final_report-hwp2020-20260814.pdf`(KoPub 설치 환경
    // 인쇄, 서브셋 내장)를 세 방법으로 재면 모두 같은 곳을 가리킨다.
    //
    // ```text
    //   연속 공백 쌍        n=359   0.4767 em (그려진 폭)
    //   공백 4개 이상 덩어리 n=59    0.4767 em
    //   183줄 최소제곱      장평 k=0.9510 · 자연 공백 0.5045 em
    //     고정값별 잔차 중앙: 0.290 -> 0.669 · 0.436 -> 0.314 · 0.484 -> 0.249 · 0.500 -> 0.269
    // ```
    //
    // 글꼴 값 0.290 은 잔차가 2.7배로 가장 나쁘다. 반각 0.5 를 유지한다.
    // 그 문서의 charPr 은 전부 `useFontSpace=0` 이다. 켜진 run 은 이 함수에 오기 전에
    // 글꼴 공백폭(`kopub_declared_space_em`, #7387)으로 갈린다.
    if c == ' ' {
        return Some(0.5);
    }
    // [#7390] ASCII 는 종전에 **일률 0.5em** 이었다. 실제 KoPub 은 비례 글꼴이라
    // `i` 232 · `N`/`H` 718 처럼 3배 넘게 갈린다(1000em 기준). 아래 표는 KOPUS 배포본
    // `KoPubDotum-*.ttf` / `KoPubBatang-*.ttf` 의 `cmap`+`hmtx` 직독이고, 굵기 3종의
    // ASCII 전진폭이 **완전히 같아** 계열당 한 벌이면 된다. 같은 표가 위 정본에 내장된
    // `KoPubDotumLight` 서브셋의 `/Widths` 와 검사한 18글자 전건에서 일치한다.
    if let Some(index) = (c as u32)
        .checked_sub(0x20)
        .filter(|_| ('\u{20}'..='\u{7E}').contains(&c))
    {
        let units = family.latin_table()[index as usize];
        if units > 0 {
            return Some(f64::from(units) / 1000.0);
        }
    }
    if matches!(family, KoPubFamily::Dotum | KoPubFamily::Batang) {
        let effective_bold = bold || primary_name.to_ascii_lowercase().contains("bold");
        if let Some(em) =
            super::kopub_symbol_metrics::advance_em(family == KoPubFamily::Dotum, effective_bold, c)
        {
            return Some(em);
        }
    }
    // [#8099] 한자·전각 기호는 한글 전진폭이 아니라 글꼴 자신의 폭(900 · 낫표 450)이다.
    // KoPub 과 KoPubWorld 의 바탕·돋움 12개 프로그램이 같은 표를 갖는다.
    if let Some(units) = kopub_cjk_symbol_units(family, c) {
        return Some(f64::from(units) / 1000.0);
    }
    // 기호 블록 전체가 이 프로그램에 있는 것은 아니다. 확인한 표에서 빠진
    // 기호·한자는 한글 전진폭으로 재분류하지 않고 기존 공급자 측정에 맡긴다.
    if is_fullwidth_symbol(c)
        || matches!(c, '\u{3164}'..='\u{318E}' | '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}'
            | '\u{FF01}'..='\u{FF5E}' | '\u{FFE0}'..='\u{FFE6}')
    {
        return None;
    }
    if matches!(family, KoPubFamily::WorldDotum | KoPubFamily::WorldBatang) {
        // World의 ASCII·현대 한글만 실제 여섯 프로그램에서 확인했다.
        // 다른 기호·CJK 블록에 한글의 고정 전진폭을 확대 적용하지 않는다.
        if !('\u{AC00}'..='\u{D7A3}').contains(&c) {
            return None;
        }
        let effective_bold = bold || primary_name.to_ascii_lowercase().contains("bold");
        let units = match family {
            KoPubFamily::WorldBatang => 936.0,
            KoPubFamily::WorldDotum if effective_bold && matches!(c, '\u{C88B}' | '\u{CC27}') => {
                1000.0
            }
            _ => 872.0,
        };
        return Some(units / 1000.0);
    }
    if is_narrow_punctuation(c) {
        return Some(0.3);
    }
    if is_cjk_char(c) || is_fullwidth_symbol(c) {
        // [#6389] KoPub돋움체 한글 전각은 872/1000em — 편람 kopub 오라클 PDF 의
        // 임베드 서브셋 CIDFont /W 직독(Light 601·Medium 319·Bold 283 글리프
        // 전원 872). 재구성도 맞는다: 한글 줄폭 = 872×장평0.98−자간 = 825HU/자
        // ≈ 오라클 잉크 실측 829. 종전 1.0 은 #2195 stage57 이 86712 한컴 PDF
        // 에서 실측한 값인데, 그 PDF 는 KoPub 미설치 환경이라 한글이 바탕으로
        // **치환해** 그린 것 — 치환 글꼴(전각 1.0em)의 폭이 KoPub face 상수로
        // 들어와 있었다. 치환 환경 문서군의 폭은 face 상수가 아니라 치환 경로가
        // 소유해야 한다. 그보다 전의 0.84 도 실물(0.872)과 미세하게 어긋나
        // r27 을 -11줄 과소시켰다. 바탕체는 같은 방법 실측 936/1000 을 쓴다 — 종전
        // 0.94 는 «사실상 일치» 로 두었지만 글자당 +3.8HU(10pt·장평 95%)라 34자 줄에서
        // +1.7px 가 되어, 한/글이 한 줄에 담는 줄을 마지막 한 음절에서 끊었다. 정본
        // `pdf/hwpx/hancom-hwp/[2027] 온새미로 1 본교재-hwp-2020.pdf` 12쪽 `…이루었는데`
        // (KoPubWorld바탕체 Light, 장평 95%·자간 −1%) 의 한글 평균 전진 878.9HU =
        // 936×0.95 − 10. 0.94 면 882.
        let factor = if family == KoPubFamily::Dotum {
            0.872
        } else {
            0.936
        };
        return Some(factor);
    }

    None
}

/// KoPub돋움체·바탕체가 지닌 상자 그리기 글리프 68자와 한컴바탕이 대신 그리는 기호의 전진폭(em).
///
/// KOPUS 배포 프로그램의 `cmap`+`hmtx` 가 모두 900/1000em 이다. U+2504–250B 와
/// U+254C 이후는 글리프가 없어 대체 글꼴의 폭에 맡긴다.
/// 문서 #749 3쪽 머리글 `요┃약`(24px·장평 75%)의 한컴 2020 Print 는 `┃` 를 KoPub돋움체
/// Bold 로 그리고 16.13px(0.90em) 뒤에서 다음 글자를 시작한다.
///
/// 블록 기호(U+2580–259F)는 `▒` 말고는 글리프가 없어 한컴바탕이 1024/1024em 으로 그린다.
/// 같은 문서 1쪽 `▍연구책임`의 `▍` 는 Haansoft Batang CID 글꼴이고 자간 −3% 를 뺀 전진이 1em 이다.
///
/// `⋅`(U+22C5)도 여섯 프로그램의 cmap 에 없다. 문서 #618 50쪽 `사회⋅공동체`(14px·장평 98%·자간 −5%)의
/// 한컴 2020 Print 는 이 글자를 Haansoft Batang 으로 그리고 12.95px(1em) 뒤에서 다음 글자를 시작한다.
fn kopub_box_drawing_em(primary_name: &str, c: char) -> Option<f64> {
    let em = match c {
        '\u{2500}'..='\u{2503}' | '\u{250C}'..='\u{254B}' => 0.9,
        '\u{2592}' => return None,
        '\u{2580}'..='\u{259F}' | '\u{22C5}' => 1.0,
        _ => return None,
    };
    matches!(
        KoPubFamily::from_primary(primary_name),
        Some(KoPubFamily::Dotum | KoPubFamily::Batang)
    )
    .then_some(em)
}

/// [#8099] KoPub 계열의 한자·전각 기호 전진폭(1000em 기준). 한글 전진폭(돋움 872 ·
/// 바탕 936)과 다르다.
///
/// KOPUS 배포 KoPub·KoPubWorld 바탕·돋움 × Light·Medium·Bold 12개 프로그램의
/// `cmap`+`hmtx` 직독이다. 지원 범위는 KoPub과 KoPubWorld를 구분하며, 한자의 미세한 굵기별 폭 차이는
/// 기존 900 단위 근사를 유지한다.
/// 한/글 Print 의 내장 서브셋(`pdf/2025 행정업무운영 편람(최종)-2020-kopub.pdf`)의
/// `/W` 도 한자·○·ㆍ·①·→·［］ 0.89–0.90, 「」 0.45 로 같다.
///
/// ```text
///   900  한자(4E00–9FFF · 3400–4DBF · F900–FAFF) · 옛 자모 ㅤ–ㆎ(3164–318E, ㆍ 포함)
///        전각 ！–～(FF01–FF5E) · ￠–￦(FFE0–FFE6) · 　〃〓 · ※
///        실제 지원이 확인된 화살표 · ①② · □○◆ · ☆ · ㉠ · ㎜ · Ⅰ
///   450  、。〈〉《》「」『』【】〔〕
///   600  ◦ · 894 ₩ · £ 533(돋움)/555(바탕) · ¥ 520(돋움)/706(바탕)
/// ```
///
/// KoPub돋움체·바탕체는 그 밖의 U+0080–U+2FFF 도 글꼴 표([`kopub_symbol_advances`])를 쓴다
/// — 같은 정본 49쪽 `(×)` 의 `×` 가 ○·→ 와 같은 전진(장평·자간 포함 0.804em)이다.
///
/// 현대 한글 호환 자모(ㄱ–ㅣ)·가나는 이 표에 넣지 않는다 — 앞은 한글 전진폭과 같고,
/// 가나는 KoPubWorld 바탕만 1024 로 달라 한/글 출력으로 확인하지 않았다.
fn kopub_cjk_symbol_units(family: KoPubFamily, c: char) -> Option<u16> {
    let batang = matches!(family, KoPubFamily::Batang | KoPubFamily::WorldBatang);
    // KoPub돋움체·바탕체는 U+0080–U+2FFF 를 글꼴 표 그대로 쓴다(× ± ¶ · Α–Ω · А–я · ─ · ∑ …).
    // KoPubWorld 는 이 범위의 라틴·기호 일부가 비례폭·굵기별로 달라(돋움 × 559) 아래
    // 공통 갈래만 쓴다.
    if matches!(family, KoPubFamily::Dotum | KoPubFamily::Batang) {
        if let Ok(cp) = u16::try_from(u32::from(c)) {
            if let Ok(index) = kopub_symbol_advances::KOPUB_SYMBOL_ADVANCES
                .binary_search_by_key(&cp, |&(code, _, _)| code)
            {
                let (_, dotum, batang_units) = kopub_symbol_advances::KOPUB_SYMBOL_ADVANCES[index];
                return Some(if batang { batang_units } else { dotum });
            }
        }
    }
    match c {
        '\u{3001}' | '\u{3002}' | '\u{3008}'..='\u{3011}' | '\u{3014}' | '\u{3015}' => Some(450),
        '\u{223C}' => Some(900),
        '\u{25E6}' => Some(600),
        '\u{20A9}' => Some(894),
        '\u{00A3}' => Some(if batang { 555 } else { 533 }),
        '\u{00A5}' => Some(if batang { 706 } else { 520 }),
        '\u{3000}' | '\u{3003}' | '\u{3013}' | '\u{203B}' => Some(900),
        '\u{3164}'..='\u{318E}'
        | '\u{4E00}'..='\u{9FFF}'
        | '\u{3400}'..='\u{4DBF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{FF01}'..='\u{FF5E}'
        | '\u{FFE0}'..='\u{FFE6}'
            if kopub_cjk_coverage::contains(
                matches!(family, KoPubFamily::WorldDotum | KoPubFamily::WorldBatang),
                c,
            ) =>
        {
            Some(900)
        }
        _ if kopub_shared_fullwidth_symbol(c) => Some(900),
        _ => None,
    }
}

/// KoPub·KoPubWorld 바탕/돋움의 Light·Medium·Bold 12개 cmap/hmtx에서
/// 공통으로 확인한 전각 900/1000em 기호다. 없는 글리프의 fallback 폭을
/// KoPub의 한글·기호 폭으로 대신하지 않는다.
fn kopub_shared_fullwidth_symbol(c: char) -> bool {
    matches!(c,
        '\u{20AC}'
         | '\u{2103}'
         | '\u{2113}'
         | '\u{2160}'..='\u{2169}'
         | '\u{2170}'..='\u{2179}'
         | '\u{2190}'..='\u{2199}'
         | '\u{21D2}'
         | '\u{21D4}'
         | '\u{2460}'..='\u{2487}'
         | '\u{249C}'..='\u{24F4}'
         | '\u{24FF}'
         | '\u{25A0}'..='\u{25A1}'
         | '\u{25A3}'..='\u{25A9}'
         | '\u{25B2}'..='\u{25B3}'
         | '\u{25B6}'..='\u{25B7}'
         | '\u{25BC}'..='\u{25BD}'
         | '\u{25C0}'..='\u{25C1}'
         | '\u{25C6}'..='\u{25C8}'
         | '\u{25CB}'
         | '\u{25CE}'..='\u{25D1}'
         | '\u{2605}'..='\u{2606}'
         | '\u{260E}'..='\u{260F}'
         | '\u{261C}'
         | '\u{261E}'
         | '\u{2640}'
         | '\u{2642}'
         | '\u{2660}'..='\u{2661}'
         | '\u{2663}'..='\u{2665}'
         | '\u{2667}'..='\u{266A}'
         | '\u{266C}'..='\u{266D}'
         | '\u{274C}'
         | '\u{2776}'..='\u{2793}'
         | '\u{3200}'..='\u{321C}'
         | '\u{3251}'..='\u{327B}'
         | '\u{327E}'..='\u{327F}'
         | '\u{32B1}'..='\u{32BF}'
         | '\u{3380}'..='\u{3384}'
         | '\u{3388}'..='\u{33CA}'
         | '\u{33CF}'..='\u{33D0}'
         | '\u{33D3}'
         | '\u{33D6}'
         | '\u{33D8}'
         | '\u{33DB}'..='\u{33DD}'
    )
}

/// KoPub 양쪽 정렬의 새 줄 경계를 판단할 때 쓰는 실제 글꼴 공백폭.
/// 저장 줄의 반각 전진폭은 유지하고, 재조판에서 압축 가능한 공백만 hmtx로 잰다.
pub(crate) fn kopub_space_advance_em(style: &TextStyle) -> Option<f64> {
    kopub_declared_space_em(style.font_family.split(',').next()?.trim())
}

/// 한양중고딕의 자연 공백은 반각이다.
///
/// 종전 550/1024em은 `76076` 35쪽의 양쪽 정렬된 줄에서 얻은 값으로,
/// 줄을 채우며 늘어난 공백을 자연 폭으로 재사용했다. 독립 한컴 2020 PDF의
/// 늘림 없는 말미 줄은 약 0.5em이며, `80168` 한컴 2024 PDF도 같은 반각을 쓴다.
/// 줄 나눔은 자연 폭으로 계산하고 양쪽 정렬의 늘림은 실제 배치에서 적용한다.
const HANYANG_JUNGGOTHIC_PDF_SPACE_UNITS: u16 = 512;

fn hanyang_junggothic_pdf_space_width(primary_name: &str) -> Option<u16> {
    (primary_name == "한양중고딕").then_some(HANYANG_JUNGGOTHIC_PDF_SPACE_UNITS)
}

// [#7418] 한양신명조는 반각 공백이다. 종전의 12pt 이상 411/1024em 보정(#3820)은
// `76076` p81 의 **condense 25 문단**에서 줄인 공백을 자연폭으로 잘못 읽은 값이었다
// (0.5em × 80% ≈ 0.40em). 같은 PDF 에서 늘림·줄임이 없는 줄의 공백은 13pt 58줄 ·
// 14pt 14줄이 0.5em 이다. 12pt 이상 본문은 condense 25, 10pt 접수증은 condense 0 이라
// 글자 크기 하한이 condense 를 대신 갈랐던 것이다. 줄임은 이제 줄 나눔의 condense
// 규칙(`text_token_fits_line_hwp`)이 맡는다.
fn hancom_pdf_space_width(primary_name: &str) -> Option<u16> {
    hanyang_junggothic_pdf_space_width(primary_name)
}

/// ㆍ(U+318D) 는 전각이다. 메트릭이 있는 글꼴은 메트릭을 믿는다(`None`).
///
/// [#7080] 종전에는 한양신명조를 뺀 **모든 글꼴에 `font_size * 0.5`** 를 박았다. 이 함수가
/// 메트릭 조회보다 **앞서** 불리므로, 메트릭 DB 도 `is_cjk_char` 휴리스틱도 전각을 주는데
/// 결과는 반각이 되는 구조였다 — `ㆍ` 하나마다 뒤 글자가 0.5 em 씩 왼쪽으로 밀린다.
///
/// 반각 규칙의 근거는 `#2070` 주석의 *"80168 개정안{{7}} p9/p13 '시ㆍ도조례' 1줄 오라클"*
/// 한 줄이었다. 저장소의 한컴 정본을 전수로 재면 **반각이 한 건도 없다.**
///
/// ```text
///   정본 PDF 608개(앞 6쪽)   U+318D 관측 158회 / 문서 38개
///     0.80 em 이상  158회 = 전건
///     반각(0.35~0.65) 0회
///
///   글꼴별 전진 중앙값
///     휴먼명조 1.000(n=73) · Batang 0.992(n=61) · MalgunGothic 0.880(n=9)
///     Dotum 1.000(n=8) · Haansoft Batang 1.001(n=6) · BatangChe 1.001(n=1)
/// ```
///
/// `#2070` 이 지목한 80168 도 쪽 제한 없이 다시 읽으면 같다 — `시ㆍ도조례` 가 세 글꼴
/// 모두 전각이다(`pdf/80168_regulatory_analysis-2022.pdf` 외 2판, 216회 전건 0.8 em 이상).
///
/// ```text
///   p21  Batang        그밖에시ㆍ도조례로   adv 1.001  /W 1.001
///   p29  MalgunGothic  에서 시ㆍ도조례로    adv 1.001  /W 1.001
///   p78  휴먼명조       1. 시ㆍ도조례로      adv 1.001  /W 1.001
/// ```
///
/// ⚠ 다만 `#2070` 이 본 것은 같은 문서번호의 **개정안 첨부**이고 위는 **규제영향분석서
/// 첨부**다. 같은 파일이 아니므로 그 관측 자체를 반증한 것은 아니다. 그 첨부가 나오면
/// 다시 재야 한다. 전수에서 반각이 0회인 이상 **반각을 기본값으로 둘 근거는 없다.**
///
/// 폴백으로 남겨 두는 이유는 메트릭이 **없는** 글꼴 때문이다 — 이 문서들이 `ㆍ` 에 태우는
/// 사용자(USER) 슬롯 글꼴 `명조` 가 그렇다(별칭도 메트릭도 없다). 그때도 답은 전각이다.
/// [#2279] 한컴바탕·한컴돋움과 함초롬(HCR) 계열은 종전대로 실측 메트릭을 믿는다(그쪽도
/// `ㆍ` = 1.0 em 이라 결과는 같다).
pub(crate) fn area_dot_fallback_width(font_family: &str, font_size: f64) -> Option<f64> {
    let fam = font_family.split(',').next().unwrap_or("").trim();
    if fam.contains("함초롬")
        || fam.contains("HCR")
        || fam.contains("한컴")
        || fam.contains("Haansoft")
    {
        return None;
    }
    Some(font_size)
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct CharWidthDecision<'a> {
    pub(crate) width_source: &'static str,
    pub(crate) measurement_character: Option<char>,
    pub(crate) base_width_px: f64,
    pub(crate) final_width_px: f64,
    /// 실제 전진 중 원점에만 적용한 옛 프로그램의 굵은 자간.
    /// glyph fit은 이 측정 결과를 빼고 자연 윤곽 폭을 사용한다.
    pub(crate) bold_tracking_px: f64,
    /// 자연 글리프 폭에 실제 적용한 자간. 줄 끝 fit도 이 기여를 소비한다.
    pub(crate) applied_letter_spacing_px: f64,
    pub(crate) metric: Option<font_metrics_data::MetricLookupDecision<'a>>,
    pub(crate) character_match: &'static str,
    pub(crate) dash_leader: bool,
    pub(crate) negative_spacing_clamped: bool,
}

/// 측정이 전각 글리프를 반각 advance 로 눌렀을 때의 `width_source`.
///
/// 페인트(`forces_halfwidth_cjk_quote`)가 같은 판정을 되묻는 데 쓰므로 문자열
/// literal 로 흩어 두지 않는다.
const HALFWIDTH_PUNCTUATION_WIDTH_SOURCE: &str = "metricHalfwidthPunctuationOverlay";

#[derive(Debug, Clone, Copy)]
struct EmbeddedWidthDecision<'a> {
    width_px: Option<f64>,
    /// 글리프 전진폭 / 글자 크기 — 격자 계산이 HU 로 내리기 전 값을 쓰도록 둔다.
    em_fraction: Option<f64>,
    width_source: &'static str,
    metric: Option<font_metrics_data::MetricLookupDecision<'a>>,
    character_match: &'static str,
}

fn measure_char_width_embedded_decision<'a>(
    font_family: &'a str,
    bold: bool,
    italic: bool,
    c: char,
    font_size: f64,
) -> EmbeddedWidthDecision<'a> {
    measure_char_width_embedded_decision_for_font(
        font_family,
        bold,
        italic,
        c,
        font_size,
        false,
        false,
        false,
    )
}

pub(crate) fn is_headline_print_face(family: &str) -> bool {
    matches!(
        css_primary_face(family),
        "HY헤드라인M" | "HYHeadLine-Medium" | "HYHeadLine M"
    )
}

/// H2HDRM 6.00(1024em)의 hmtx. 저장소의 폭 표는 같은 이름의 1.00 버전이다.
/// 이 버전이 실린 독립 인쇄본에서 읽은 글자만 싣는다(문서 #725 12~17쪽 차례).
fn headline_600_advance(c: char) -> Option<u16> {
    Some(match c {
        '"' => 384,
        '%' => 817,
        '&' | '0'..='9' | '?' | 'A' | 'X' | 'a' | 'b' | 'd' => 597,
        '\'' => 213,
        '(' => 298,
        '+' => 601,
        '/' => 393,
        '<' => 596,
        '>' => 602,
        'B' | 'C' | 'D' => 644,
        'E' => 518,
        'G' => 651,
        'H' => 650,
        'K' => 620,
        'L' => 472,
        'M' => 825,
        'P' => 580,
        'R' => 610,
        'U' | 'V' | 'o' => 640,
        'W' => 939,
        'Y' => 565,
        'Z' => 497,
        'c' | 'y' => 593,
        'e' => 632,
        'f' => 433,
        'g' => 606,
        'h' => 615,
        'i' => 290,
        'j' => 346,
        'k' | 's' | 'v' => 555,
        'l' => 288,
        'm' => 867,
        'n' => 603,
        'p' => 608,
        'r' => 415,
        't' => 428,
        'u' => 613,
        'w' => 811,
        'x' => 512,
        '~' => 725,
        '.' => 248,
        _ => return None,
    })
}

/// CSS 글꼴 체인의 첫 face 이름(따옴표·앞뒤 공백 제외).
///
/// 글자마다 불리므로 대부분인 단일 이름은 그대로 돌려준다. 결과는 분리·다듬기와 같다.
fn css_primary_face(font_family: &str) -> &str {
    let plain = !font_family.contains([',', '\'', '"'])
        && !font_family.starts_with(char::is_whitespace)
        && !font_family.ends_with(char::is_whitespace);
    if plain {
        return font_family;
    }
    font_family
        .split(',')
        .next()
        .unwrap_or(font_family)
        .trim()
        .trim_matches('\'')
        .trim_matches('"')
}

/// [#7092] `font_metric_trusted` — 메트릭 표를 그 글꼴 자신의 폭으로 믿을 수 있는지
/// (TTF 선언 · 대체 없음). 스타일을 모르는 호출은 거짓으로 종전 측정을 따른다.
///
/// [#8079] `regular_bold_advance` — 굵은 글자의 전진폭을 같은 family 보통 표에서 읽는다.
/// 선언 face 가 TrueType 일 때만 참이다(HFT 프로그램은 제 Bold 전진폭을 쓴다).
/// 스타일을 모르는 호출은 거짓으로 종전 측정을 따른다.
#[allow(clippy::too_many_arguments)]
fn measure_char_width_embedded_decision_for_font<'a>(
    font_family: &'a str,
    bold: bool,
    italic: bool,
    c: char,
    font_size: f64,
    font_metric_trusted: bool,
    hft_hangul_face: bool,
    regular_bold_advance: bool,
) -> EmbeddedWidthDecision<'a> {
    let primary_name = css_primary_face(font_family);
    if let Some(em) = font_metrics_data::original_glyph_advance_em(primary_name, bold, italic, c) {
        return EmbeddedWidthDecision {
            width_px: Some(quantize_hwp_px(font_size * em)),
            em_fraction: Some(em),
            width_source: "measuredOriginalGlyph",
            metric: None,
            character_match: "hit",
        };
    }
    if let Some(em) = kopub_char_advance_em(primary_name, bold, c) {
        // 장평·자간을 적용할 장치 격자까지 원본 em 비율을 보존한다.
        // 먼저 HU로 자르면 11pt·장평98% 등에서 한 격자를 더 잃는다.
        return EmbeddedWidthDecision {
            width_px: Some(quantize_hwp_px(font_size * em)),
            em_fraction: Some(em),
            width_source: "kopubTable",
            metric: None,
            character_match: "hit",
        };
    }
    let Some(mm) =
        font_metrics_data::find_metric_decision_for_character(primary_name, bold, italic, c)
    else {
        return EmbeddedWidthDecision {
            width_px: None,
            em_fraction: None,
            width_source: "metricMiss",
            metric: None,
            character_match: "notApplicable",
        };
    };
    // HWP 반각 처리: space 및 한컴이 반각으로 처리하는 구두점/기호.
    //
    // [#6646] 묶음 빈칸(U+00A0)은 **줄바꿈만 막는 공백**이라 전진폭이 일반 공백과
    // 같아야 하는데, 글꼴 글리프 폭을 그대로 쓰면 같은 문서 안에서도 글꼴마다
    // 제각각이 된다 — `exam_eng.hwp` 1쪽 실측: 일반 공백은 어느 글꼴이든 7.667px
    // 인데 묶음 빈칸은 `Times New Roman` 3.827 · `HY신명조` 5.093 ·
    // `한양신명조` 7.747 이다. 글꼴 표 자체도 567개 중 149개에서 두 값이 다르고
    // **50개는 0** 이라(글자가 자리를 안 차지한다는 뜻) 그대로 쓸 수 없다.
    //
    // 공백과 같은 갈래로 넣어 글꼴과 무관하게 같은 폭을 쓴다. 아래 갈래는 이미
    // `hancom_pdf_space_width` 오버레이와 `em/2` 폴백을 갖고 있어, 공백에 대해
    // 검증된 회계를 그대로 물려받는다.
    let c = if c == '\u{00A0}' { ' ' } else { c };
    let (w, width_source) = if c == ' ' {
        if let Some(width) = hancom_pdf_space_width(primary_name) {
            (width, "metricSpaceOverlay")
        } else {
            (mm.metric.em_size / 2, "metricHalfSpace")
        }
    } else {
        // 원 프로그램에서 확인한 글리프는 예전 부분 폭 표의 결측으로 버리지 않는다.
        let verified_true_type_width = font_metric_trusted
            .then(|| font_metrics_data::verified_program_glyph_width(mm.metric, c))
            .flatten();
        let Some(glyph_w) = verified_true_type_width.or_else(|| mm.metric.get_width(c)) else {
            return EmbeddedWidthDecision {
                width_px: None,
                em_fraction: None,
                width_source: "metricCharacterMiss",
                metric: Some(mm),
                character_match: "miss",
            };
        };
        // [#8079] 굵은 글자는 Bold 면으로 그리되 전진폭은 같은 family 보통 면의 값이다.
        // 보통 표에 없는 글자는 Bold 폭을 그대로 쓴다(결측을 0 폭으로 만들지 않는다).
        let glyph_w = regular_bold_advance
            .then(|| font_metrics_data::regular_advance_metric(mm.metric))
            .flatten()
            .and_then(|regular| regular.get_width(c))
            .unwrap_or(glyph_w);
        // 확인된 TrueType 프로그램의 cmap/hmtx는 표 모양으로 추측한 결측보다 우선한다.
        // 실제 글리프가 1em이어도 Latin-1 표가 0/1em으로만 구성될 수 있다.
        // 검증된 face·문자만 lookup에 있으며 HFT·치환·불명 face의 호환 폭은 유지한다.
        // [#7051] HWP3 변환본의 HFT 한글 전용 face 는 ASCII 를 반각(`em/2`)으로 전진시킨다.
        //
        // HWP3 시절 HFT 글꼴(`명조`·`신명 세명조`·`한양신명조` 등)은 한글 전용이고 ASCII
        // 글리프를 한글 em 의 절반 폭으로 그린다. rhwp 는 이 글꼴을 TTF(`명조`→`HY견명조`)로
        // 치환한 뒤 **치환 글꼴의 비례 폭**을 그대로 쓰므로 ASCII 가 42% 넓어진다.
        //
        // 한컴 정본은 `pdf/pr7268/`의 추적 분할본으로 보존한다(MCP engine 2024 /
        // 13.0.0.3901, 763쪽). `hwp3-sample10-hwp5-p301-600-2024.pdf`의 189쪽은
        // 이 문서의 489쪽이며, 생성·분할 provenance는 `mydocs/pr/archives/pr_7268_review.md`에
        // 있다. 그 쪽 실측이 값을 말한다(9pt, em=12px):
        //
        // ```text
        //   'TABLESPACE(ROLLBACK_DATA),'          26자  156.64px  자당 6.025  = 0.502 em
        //   'TEMPORARY'                            9자   54.13px  자당 6.015  = 0.501 em
        //   'TABLESPACE(TEMPORARY_DATA),USER'     31자  186.70px  자당 6.023  = 0.502 em
        //   420·198·491쪽 ASCII 낱말 중위값       6.017 · 6.023 · 6.021        = 0.502 em
        // ```
        //
        // 그래서 놓치고 있던 것: 같은 문단의 저장 LineSeg 는 `ts=0/93/157` 로 3줄이고 줄폭은
        // 42520HU(566.9px)다. 반각이면 93자가 546.0px 로 들어가지만 rhwp 의 0.737em 로는
        // 804.7px 이 되어 글자가 **용지 밖 136.4px** 까지 나갔다(저장 끊음은 지켰다).
        //
        // 적용 경계는 둘을 **함께** 본다.
        //
        //  · `FontSubstitutionBoundary::Hft` — 한글 전용 HFT face 만. 진짜 영문 HFT
        //    (`LegacyLatin` 경계 — HCI Poppy·BT 계열·영문 안상수체)는 비례 글꼴이라 제외한다.
        //  · `ResolvedStyleSet::hwp3_variant` — HWP3→HWP5 변환본만. **이 게이트가 없으면
        //    안 된다**: `samples/exam_kor.hwp` 는 legacy HFT 이름(`신명 견명조` 등)을 쓰는
        //    진짜 HWP5 문서인데, 그 6쪽 큰 숫자 `6` 은 한컴 정본(`pdf/exam_kor-2022.pdf`)에서
        //    26.93px = 0.645 em 이다(반각 20.87px 이 아니다). 같은 HFT 이름이라도
        //    HWP3 시대 저장본만 반각으로 조판된다.
        let hft_hangul_halfwidth_ascii = hft_hangul_face && c.is_ascii_graphic();
        // [#8315] 기호 슬롯 글자 `† ‡ • ‥ …`(#8136)는 한/글이 기호 슬롯 글꼴의 전진폭을 그대로
        // 쓴다. 기호 슬롯 글꼴만 바꾼 합성 입력(한/글 2024 Print)에서 궁서·바탕·돋움·굴림·굴림체
        // ·HY견명조·HY중고딕·휴먼명조·한양신명조 모두 `‥`·`…` 가 hmtx 1.0em(Print 1.012)이고,
        // 맑은 고딕·함초롬바탕은 표의 좁은 값(0.44·0.74 / 0.64·0.96) 그대로다. 반각으로 누른
        // 글꼴은 없다. 이 범위의 나머지(따옴표 = 영문 슬롯, `‣` `․` `‧`)만 종전 규칙을 따른다.
        let is_halfwidth_punct = matches!(c, '\u{2018}'..='\u{2027}')
            && !matches!(
                c,
                '\u{2020}' | '\u{2021}' | '\u{2022}' | '\u{2025}' | '\u{2026}'
            );
        // [#7092] 고정폭 표의 작은따옴표는 글꼴이 지닌 전각이 진짜 값이다. `·` 는 이미
        // `is_monospace_metric` 으로 이 갈래를 빼 두었는데, `‘`·`’` 는 face 를 보지 않고
        // 전부 0.3em 으로 눌러 왔다. 저장소 한컴 정본 623개 전수(앞 6쪽·리더 반복 제외,
        // 같은 줄 한글 전진폭 대비 비율)와 글꼴 파일이 같은 값을 말한다.
        //
        // ```text
        //   정본 비율   GulimChe  ‘ n=10 1.011 · ’ n=6  1.000
        //               BatangChe ‘ n=12 1.000 · ’ n=8  1.000
        //               DotumChe  ‘ n=12 1.000 · ’ n=12 1.000   (34건 전부 0.98 이상)
        //   글꼴 파일   ttfs/windows/{gulim,batang}.ttc 의 GulimChe·BatangChe
        //               `quoteleft`·`quoteright` = 1024/1024 = 1.000 em
        //   같은 문서   1730000_selection_report(돋움체) 한/글 1.000 ↔ 수정 전 rhwp 0.299
        //               rowbreak_cell_picture_only_paragraph(굴림체) 1.009 ↔ 0.299
        // ```
        //
        // 비고정폭 face 는 이 변경의 범위 밖이다 — 같은 이름이 TrueType/HFT 두 realization 으로
        // 갈리고(휴먼명조 `‘` 1.010 ↔ 0.24), 기호 슬롯 선택 축이 따로 있다(#7092 잔여).
        //
        // [#7702] 글꼴 파일로 폭이 확인된 TTF face(`font_metric_trusted`)의 곡선 따옴표도
        // 진짜 값이다. 좁힘의 근거였던 `2022년 국립국어원 업무계획` 3쪽의 좁은 `‘` 는 전부
        // HFT `한양중고딕`(정본 Type3) 이었고, 같은 문서의 TTF 휴먼명조 `’` 는 1.0em 이다.
        // 한/글은 HFT 를 제 글리프로 그리므로 그 face 를 빌린 TTF 표(HY중고딕)의 전각이
        // 틀린 것이지 TTF 글리프가 틀린 것이 아니다.
        // 고정폭 표의 큰따옴표도 원 프로그램의 전각이다. 종류 미상으로 저장된
        // 바탕체의 독립 Print는 “/” 뒤에 한글과 같은 1em을 소비한다.
        // TrueType 선언 유무로 같은 고정폭 프로그램의 전진을 반각으로 바꾸지 않는다.
        let quote_width_is_authentic =
            matches!(c, '\u{2018}' | '\u{2019}' | '\u{201C}' | '\u{201D}')
                && (is_monospace_metric(mm.metric) || font_metric_trusted);
        let is_narrow_unicode_punct =
            matches!(c, '\u{2018}' | '\u{2019}' | '\u{2027}') && !quote_width_is_authentic;
        // [#7092] 전각으로 **적힌** 가운뎃점은 대개 글꼴이 지닌 진짜 값이다 — 결측 글리프는
        // DB 가 0 으로 적는다. 다만 한/글 정본으로 입증된 범위는 TTF 로 선언되고 대체되지
        // 않은 글꼴뿐이라, 그 밖(HFT · 종류 불명 · 대체됨)과 폭 정보 없는 표는 종전대로 좁힌다.
        let is_b7_notdef_artifact = c == '\u{00B7}'
            && glyph_w >= mm.metric.em_size
            && !is_monospace_metric(mm.metric)
            && (!font_metric_trusted || latin1_table_is_uninformative(mm.metric));
        if let Some(width) = verified_true_type_width {
            (width, "metricTrueTypeGlyph")
        } else if hft_hangul_halfwidth_ascii {
            (mm.metric.em_size / 2, "metricHftHangulHalfwidthAscii")
        } else if (is_narrow_unicode_punct && glyph_w >= mm.metric.em_size) || is_b7_notdef_artifact
        {
            (
                (mm.metric.em_size as f64 * 0.3) as u16,
                "metricNarrowPunctuationOverlay",
            )
        } else if is_halfwidth_punct && !quote_width_is_authentic && glyph_w >= mm.metric.em_size {
            (mm.metric.em_size / 2, HALFWIDTH_PUNCTUATION_WIDTH_SOURCE)
        } else {
            (glyph_w, "embeddedMetric")
        }
    };
    EmbeddedWidthDecision {
        width_px: Some(quantize_hwp_px(
            w as f64 * font_size / mm.metric.em_size as f64,
        )),
        em_fraction: Some(w as f64 / mm.metric.em_size as f64),
        width_source,
        metric: Some(mm),
        character_match: "hit",
    }
}

pub(crate) fn char_width_decision<'a>(
    chars: &[char],
    cluster_len: &[u8],
    i: usize,
    style: &'a TextStyle,
    allow_supplemental: bool,
) -> CharWidthDecision<'a> {
    let contextual = super::super::arabic_context::advances(chars, style);
    measure_scalar_advance(
        chars,
        cluster_len,
        i,
        style,
        allow_supplemental,
        AdvancePurpose::Layout,
        contextual.as_ref().and_then(|widths| widths[i]),
    )
}

/// Resolve a missing Common Indic Number Form after all ordinary and prepared
/// advances. A supplied real glyph wins even in a font whose original type
/// was unspecified. The Hancom fallback applies only to a verified HCR miss.
fn visible_missing_glyph_fallback_advance(
    style: &TextStyle,
    ch: char,
    width_source: &str,
    purpose: AdvancePurpose,
) -> Option<(f64, &'static str)> {
    if width_source != "heuristicHalfwidth" || style.source_font_is_hft {
        return None;
    }
    let family = style
        .metric_font_family
        .as_deref()
        .unwrap_or(&style.font_family);
    // The original KoPub Dotum Bold program has no counting-rod sign.
    // Hancom 2020 Print of #7623 uses the Haansoft Batang missing-glyph
    // cell at a full em. A real supplied glyph still wins below.
    let print_em = if ch == '\u{1D372}'
        && style.bold
        && !style.italic
        && matches!(
            css_primary_face(family),
            "KoPub돋움체 Bold" | "KoPubDotum Bold" | "KoPub Dotum Bold" | "KoPubDotumBold"
        ) {
        1.0
    } else {
        font_metrics_data::indic_number_print_notdef_em(family, style.bold, style.italic, ch)?
    };
    if let Some(font) = style
        .native_otf_metrics
        .as_deref()
        .filter(|font| font.has_glyph(ch))
    {
        return font
            .source_ttf_advance_em(ch)
            .map(|em| (em, "nativeTrueType"))
            .or_else(|| font.advance_em(ch).map(|em| (em, "nativeOtf")));
    }
    // Hancom breaks the line using the document's unassigned character slot.
    // Its visible substitute is fitted inside the resulting line: an isolated
    // Gulim glyph zero gets a full em, while 85 slots fit in a 425.2 pt line
    // at 10 pt. Real character glyphs above keep their own advance throughout.
    if purpose == AdvancePurpose::LineBreak && ch != '\u{1D372}' {
        return None;
    }
    let explicit_em = style
        .native_otf_metrics
        .as_deref()
        .filter(|_| style.glyph_fallback_advance_explicit)
        .and_then(|font| font.visible_notdef_advance_em());
    Some((explicit_em.unwrap_or(print_em), "missingGlyphAdvance"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AdvancePurpose {
    LineBreak,
    Layout,
    GlyphFit,
}

fn measure_scalar_advance<'a>(
    chars: &[char],
    cluster_len: &[u8],
    i: usize,
    style: &'a TextStyle,
    allow_supplemental: bool,
    purpose: AdvancePurpose,
    contextual_advance: Option<f64>,
) -> CharWidthDecision<'a> {
    let (font_size, ratio, _) = style_params(style);
    // 줄 채움의 원문 스칼라와 paint의 확정 표시 기호는 같은 advance를 쓴다.
    // 원문 오프셋과 클러스터 소속은 그대로 유지한다.
    // 실제 공급된 원 PUA 프로그램은 표시용 Unicode 대체보다 먼저 선택한다.
    // 표시 단계가 원 glyph를 보존해도 여기서 다시 대체하면 원 hmtx가
    // 도달하지 않아 배치와 paint가 서로 다른 전진폭을 소비한다.
    let c = if style
        .native_pua_metrics
        .as_ref()
        .is_some_and(|program| program.advance_em(chars[i]).is_some())
    {
        chars[i]
    } else {
        super::super::composer::single_scalar_display_char(chars[i])
    };
    let font_size = if matches!(c, ' ' | '\u{00A0}') {
        space_metric_font_size(style, font_size, style.layout_half_space)
    } else {
        font_size
    };
    // [#7418] 영문 슬롯으로 재는 구두점 — 글꼴·폭 표·자간·장평만 영문 슬롯 값이고, 배치가
    // 얹는 여분(양쪽 정렬 등)은 run 의 값 그대로다. 비ASCII 구두점은 재조판
    // composer가 결정한 run 슬롯을 따른다. 저장 run의 표시 글꼴과 다른 폭을 덮어쓰지 않는다.
    let latin = c
        .is_ascii_punctuation()
        .then_some(style.ascii_punct_latin.as_deref())
        .flatten();
    let hanyang_fallback_ink =
        crate::renderer::legacy_font_advances::uses_hanyang_fallback_ink(style, latin, c);
    let ratio = latin.map_or(ratio, |l| if l.ratio > 0.0 { l.ratio } else { 1.0 });
    let letter_spacing = latin.map_or(style.letter_spacing, |l| l.letter_spacing);
    // 한컴 Print는 휴먼명조·HCI Poppy·한양중고딕 HFT 위첨자의 자간에
    // 축소된 크기를 적용한다. 치유농업 시행계획 6쪽의 숫자와 화살표도
    // 이 크기를 써야 독립 Print의 전진과 일치한다. 첨자 공백은 본문 em을 유지한다.
    // HY헤드라인M 아래첨자도 같다(문서 #523 1쪽: 34pt, 자간 -13%, 한/글 2020 Print의 음절
    // 전진 25.25px = 29.01px × 0.87).
    let script_face = || {
        latin
            .map_or(style.original_glyph_metric_family.as_deref(), |slot| {
                slot.original_glyph_metric_family.as_deref()
            })
            .map(String::as_str)
            .unwrap_or_else(|| {
                css_primary_face(latin.map_or(&style.font_family, |slot| &slot.font_family))
            })
    };
    let letter_spacing = if style.script_metrics
        == super::super::script_metrics::ScriptMetricsContract::Hangul2024
        && !c.is_whitespace()
        && if latin.map_or(style.source_font_is_hft, |slot| slot.source_font_is_hft) {
            style.superscript
                && matches!(
                    script_face(),
                    "휴먼명조" | "HumanMyeongJo" | "HCI Poppy" | "한양중고딕"
                )
        } else {
            style.subscript && script_face() == "HY헤드라인M"
        } {
        style.script_font_size(letter_spacing)
    } else {
        letter_spacing
    };
    // 한컴 Print는 옛한글 음절 뒤의 U+200B에도 원문 위치를 남기고 전진은
    // 소비하지 않는다. 기호의 폭 대체나 자간을 적용하기 전에 처리한다.
    let zero_width_source = match (cluster_len[i], c) {
        (0, _) => Some("clusterContinuation"),
        (_, '\u{200B}') => Some("zeroWidthSpace"),
        // 결합 원은 원점 주위에 그린다. 단독 표시는 셀 가운데에 놓인다.
        (_, '\u{20DD}') => Some("combiningEnclosingCircle"),
        // 한컴 2020 인쇄에서 줄 머리의 단독 결합 네모 뒤 공백도 같은 원점에서 시작한다.
        // 이 글자를 독립 글리프로 가진 HFT 는 그 글리프의 칸만큼 전진한다.
        (_, '\u{20DE}')
            if super::super::glyph_fit::hft_enclosing_square_advance_em(style).is_none() =>
        {
            Some("combiningEnclosingMark")
        }
        // 라틴 결합 발음 기호는 HFT 에 없어 한컴바탕의 전진 0 글리프로 앞 글자 위에
        // 겹친다. 문서 #557 244쪽의 `ä`·`û` 는 뒤 글자가 기본 글자의 끝에서 시작한다.
        (_, '\u{0300}'..='\u{034E}' | '\u{0360}'..='\u{036F}')
            if style.source_font_is_hft && !style.natural_program_metrics =>
        {
            Some("combiningDiacriticalMark")
        }
        // 한컴 2020·2024 인쇄는 혼자 남은 하위 서로게이트를 `□` 로 그리고 전진하지 않는다.
        // 상위 반쪽은 전각으로 전진하므로 출처를 확인한 run 만 해당한다.
        (_, '\u{25A1}') if style.unpaired_low_surrogate => Some("unpairedLowSurrogate"),
        _ => None,
    };
    if let Some(width_source) = zero_width_source {
        return CharWidthDecision {
            width_source,
            measurement_character: None,
            base_width_px: 0.0,
            final_width_px: 0.0,
            bold_tracking_px: 0.0,
            applied_letter_spacing_px: 0.0,
            metric: None,
            character_match: "notApplicable",
            dash_leader: false,
            negative_spacing_clamped: false,
        };
    }
    if cluster_len[i] == 1
        && super::super::conjoining_jamo::is_mark(c)
        && style.isolated_jamo_font == Some(crate::renderer::IsolatedJamoFont::HcrDotum)
    {
        // 독립 2020 Print의 HCRDotum 단독 중성·종성은 표시하되 전진하지 않는다.
        // 초성으로 시작하는 조합 내부는 위 clusterContinuation 경로가 소유한다.
        return CharWidthDecision {
            width_source: "isolatedConjoiningJamo",
            measurement_character: None,
            base_width_px: 0.0,
            final_width_px: 0.0,
            bold_tracking_px: 0.0,
            applied_letter_spacing_px: 0.0,
            metric: None,
            character_match: "notApplicable",
            dash_leader: false,
            negative_spacing_clamped: false,
        };
    }
    if c == '\u{FFFC}' {
        return CharWidthDecision {
            width_source: "inlineObjectPlaceholder",
            measurement_character: None,
            base_width_px: 0.0,
            final_width_px: 0.0,
            bold_tracking_px: 0.0,
            applied_letter_spacing_px: 0.0,
            metric: None,
            character_match: "notApplicable",
            dash_leader: false,
            negative_spacing_clamped: false,
        };
    }
    if c == '\u{2007}' {
        // [#6597] 고정폭 빈칸(HWP5 문자 컨트롤 31 → `U+2007`)의 전진폭은 **0.25em** 이다.
        //
        // 한/글 오라클 PDF 를 `rawdict` 글자 origin 델타로 재면 **일반 공백의 정확히
        // 절반**이다 (문서 `30307`, 글꼴 14.99pt):
        //
        // ```text
        // `권고일자<FW> : `(13쪽)          `자` advance 14.992 → 다음까지 18.710 ⇒ 3.718pt
        // ` ○<FW><FW>국민소통창구와`(5쪽)   `○` advance 14.992 → 22.428 ⇒ 7.436/2 = 3.718pt
        // (대조) 일반 공백 U+0020                                        7.436pt
        // ```
        //
        // 3.718 / 14.992 = 0.248em. 종전 `0.5` 는 정확히 두 배라, 이 문서의 글머리
        // ` ○<FW><FW>` 줄이 전부 10px 오른쪽으로 밀렸다(컨트롤 31 이 35회).
        // 리터럴 U+2007은 글꼴의 표 숫자 전진폭을 쓴다. 같은 표시 문자로
        // 읽은 HWP 코드 31은 위 독립 출력으로 확인한 0.25em을 유지한다.
        let base_width_px = if style.literal_figure_space {
            style
                .literal_figure_space_em
                .map(|em| font_size * em)
                .unwrap_or_else(|| {
                    measure_scalar_advance(
                        &['0'],
                        &[1],
                        0,
                        style,
                        false,
                        AdvancePurpose::GlyphFit,
                        None,
                    )
                    .base_width_px
                })
        } else {
            font_size * 0.25
        };
        // 원본 글자 모양에서 크기를 해소한 코드 31·fwSpace만 한컴 인쇄의
        // 4 HU 격자에 맞춘다. 일반 측정의 1/4em과 리터럴의 숫자 폭은 유지한다.
        let advance = base_width_px * ratio;
        let glyph_advance = if style.literal_figure_space || !style.resolved_font_size {
            advance + glyph_letter_spacing(style.letter_spacing, advance, font_size)
        } else {
            let spacing = if font_size > 0.0 {
                style.letter_spacing / font_size
            } else {
                0.0
            };
            hancom_device_advance_px(0.25, font_size, ratio, spacing, true)
        };
        let applied_letter_spacing_px = glyph_advance - advance;
        let final_width_px = glyph_advance + style.extra_char_spacing;
        return CharWidthDecision {
            width_source: if style.literal_figure_space {
                "literalFigureSpace"
            } else {
                "figureSpace"
            },
            measurement_character: None,
            base_width_px,
            final_width_px,
            bold_tracking_px: 0.0,
            applied_letter_spacing_px,
            metric: None,
            character_match: "notApplicable",
            dash_leader: false,
            negative_spacing_clamped: false,
        };
    }

    // [#7387] `CharShape.use_font_space` 가 켜진 run 의 공백은 반각이 아니라 **영문 슬롯**
    // 글꼴이 선언한 공백 전진폭이다. 아래 메트릭 갈래는 공백을 무조건 `em_size/2` 로
    // 누르고(그 run 자신의 글꼴로), 영문 슬롯을 볼 방법이 없으므로 여기서 먼저 가른다.
    // 묶음 빈칸은 #6646의 반각 글꼴 메트릭을 사용하되, 원본 제어와 리터럴 모두
    // `useFontSpace`의 영문 공백을 소비하지 않는다. 한컴 2024 Print에서 글꼴 3종,
    // 장평 3종, 자간 3종과 useFontSpace 양쪽을 대조한 54행에서 확인했다.
    //
    // 폭은 메트릭 갈래와 같은 `quantize_hwp_px` 격자(1/75px = HWPUNIT)에 올린다.
    // 이게 없으면 영문 슬롯 글꼴의 공백이 마침 반각과 같은 run(예: 영문 슬롯이
    // 휴먼명조 — 256/512 = 0.5 em)까지 공백마다 0.013px 씩 어긋난다.
    // 제어문자 30 이 아니라 글자로 저장된 U+00A0 은 영문 슬롯 프로그램의 글리프 폭으로
    // 나아간다. 한컴 2020 Print 에서 함초롬바탕·함초롬돋움 0.3em, 맑은 고딕 0.352em,
    // 바탕·굴림 0.5em 이며 한글·한자·기호 슬롯의 글꼴을 바꾸어도 폭이 같다.
    let literal_nb_space_em = (c == '\u{00a0}')
        .then_some(style.literal_nb_space_em)
        .flatten();
    let font_space_width = literal_nb_space_em
        .or_else(|| {
            (c == ' ' || (c == '\u{00a0}' && style.inherited_half_space_em))
                .then_some(style.font_space_em)
                .flatten()
        })
        .map(|em| quantize_hwp_px(font_size * em));
    // 글리프 전진폭 / 글자 크기. 메트릭 갈래는 HU 로 내리기 전 값을 쓴다.
    let mut em_exact: Option<f64> = None;
    let mut source_hft_metric = false;
    let mut measurement_character = None;
    let (base_width_raw, width_source, metric, character_match) = if let Some(w) = font_space_width
    {
        let source = if literal_nb_space_em.is_some() {
            "literalNbSpace"
        } else {
            "useFontSpace"
        };
        (w, source, None, "notApplicable")
    } else if c.is_ascii_digit() && style.latin_decimal_halfwidth {
        em_exact = Some(0.5);
        (
            quantize_hwp_px(font_size * 0.5),
            "measuredOriginalGlyph",
            None,
            "exact",
        )
    } else if let Some(em) = font_metrics_data::implicit_rule_advance_em(chars[i], style) {
        em_exact = Some(em);
        (
            quantize_hwp_px(font_size * em),
            "implicitSymbolProgram",
            None,
            "hit",
        )
    } else if let Some(em) = style
        .native_pua_metrics
        .as_ref()
        .and_then(|program| program.advance_em(c))
    {
        em_exact = Some(em);
        (font_size * em, "verifiedSourcePua", None, "exact")
    } else if let Some(enclosed) = crate::renderer::enclosed_pua(c) {
        // 한컴 합성 PUA 기호의 전진은 1em이다. 독립 Print와 Haansoft Batang의
        // 해당 PUA hmtx가 같은 값을 준다. 뒤따르는 일반 □의 글꼴 폭과 구분한다.
        (font_size, enclosed.width_source(), None, "notApplicable")
    } else {
        // [#7391] 폭 표를 고를 때만 선언 face 로 되돌린다.
        let metric_family = match latin {
            Some(l) => l.metric_font_family.as_deref().unwrap_or(&l.font_family),
            None => style
                .metric_font_family
                .as_deref()
                .unwrap_or(&style.font_family),
        };
        let display_family = latin.map_or(&style.font_family, |l| &l.font_family);
        // 버전 선언은 폭만 바꾼다. 글리프 결측과 공급 판정은 원래 face를 그대로 쓴다.
        let headline_600 =
            metric_family == crate::renderer::legacy_font_advances::HEADLINE_600_METRIC_FACE;
        let metric_family = if headline_600 {
            display_family
        } else {
            metric_family
        };
        let measured_family =
            crate::renderer::legacy_font_advances::measurement_face(metric_family);
        source_hft_metric = font_metrics_data::is_legacy_hft_metric_face(measured_family);
        // 한컴 2020 Print는 HCI Poppy를 굴림으로 그릴 때 일반 Poppy 전진을
        // 유지하고 윤곽에 굵게를 적용한다. 확인된 표시 대체에서만 폭을 구분한다.
        let measured_bold = crate::renderer::legacy_font_advances::measurement_bold(
            metric_family,
            style.bold,
            style.regenerated_font_metrics,
        ) && !(metric_family == "HCI Poppy"
            && css_primary_face(display_family) == "Gulim"
            && !style.italic);
        // 표시할 옛한글 한 음절에 원 프로그램의 가시 호환 글리프가 있으면
        // 다음 글자도 그 글리프의 hmtx 뒤에서 시작한다. 자모 주소는 유지한다.
        let cluster = (cluster_len[i] > 1).then(|| {
            chars[i..i + usize::from(cluster_len[i])]
                .iter()
                .collect::<String>()
        });
        let cluster_glyph = cluster
            .as_deref()
            .and_then(crate::renderer::pua_glyph::candidate);
        // 원 프로그램이 공급한 호환 글리프가 있으면 그 폭을 먼저 쓴다.
        let old_glyph_metric = cluster
            .as_deref()
            .filter(|_| !style.source_font_is_hft || style.natural_program_metrics)
            .and_then(|text| crate::renderer::pua_glyph::source_program_glyph(style, text))
            .map(|(glyph, advance)| (glyph, advance, None))
            .or_else(|| {
                cluster_glyph
                    .filter(|glyph| crate::renderer::pua_oldhangul::is_pua_old_hangul(*glyph))
                    .and_then(|glyph| {
                        style
                            .selected_primary_font_program
                            .and_then(|_| {
                                font_metrics_data::old_hangul_syllable_advance_em(
                                    css_primary_face(display_family),
                                    style.bold,
                                    style.italic,
                                    glyph,
                                )
                            })
                            .map(|em| (glyph, em, None))
                            .or_else(|| {
                                if latin.is_some() {
                                    return None;
                                }
                                font_metrics_data::declared_old_hangul_fallback(style, glyph)
                                    .map(|(metric, em)| (glyph, em, Some(metric)))
                            })
                    })
            })
            .or_else(|| {
                if latin.is_some() {
                    return None;
                }
                font_metrics_data::legacy_jamo_supplier(style, cluster.as_deref()?)
                    .map(|(metric, glyph, em)| (glyph, em, Some(metric)))
            });
        let metric_character = cluster_glyph
            .filter(|glyph| ('가'..='힣').contains(glyph))
            .unwrap_or(c);
        let original_glyph_face = latin
            .map_or(style.original_glyph_metric_family.as_deref(), |slot| {
                slot.original_glyph_metric_family.as_deref()
            });
        // [#8079] 표시용 TTF의 보통 폭은 원본 프로그램의 굵은 폭이 아니다.
        // 원본 글리프 소유가 남아 있고 유형이 미확정이면 종전 굵은 폭을 유지한다.
        // 실제 TTF가 명시된 슬롯과 원본 프로그램 소유가 없는 슬롯은 기존 계약을 쓴다.
        let source_hft = latin.map_or(style.source_font_is_hft, |slot| slot.source_font_is_hft);
        let source_ttf = latin.map_or(style.source_font_is_ttf, |slot| slot.source_font_is_ttf);
        let regular_bold_advance = !source_hft && (source_ttf || original_glyph_face.is_none());
        let implicit_symbol_em = font_metrics_data::implicit_symbol_advance_em(chars[i]);
        let verified_non_hft_em = (!source_hft
            && matches!(metric_character, '\u{25AA}' | '\u{25E6}'))
        .then(|| {
            font_metrics_data::find_metric(
                css_primary_face(measured_family),
                measured_bold,
                style.italic,
            )
        })
        .flatten()
        .and_then(|found| {
            font_metrics_data::verified_non_hft_glyph_width(found.metric, metric_character)
                .map(|width| f64::from(width) / f64::from(found.metric.em_size))
        });
        // 기호 슬롯 한양신명조(HFT)에는 U+2022 가 없다. 한컴 2024 Print 는 영문 슬롯
        // 프로그램에도 없으면 한컴바탕으로 그리고 그 전진(474/1024em)을 쓴다(#10094,
        // 2024work 25쪽). 영문 슬롯을 굴림이 공급하는 인쇄 환경은 그 굴림으로 그리며
        // 원본 칸 1em 을 유지한다(#10127, mode4 최종보고서 329쪽: `HCI Poppy` 글꼴 객체,
        // 12pt 에서 `•` 원점 95.88 → 공백 106.68 → 첫 한글 112.08).
        // 원본 프로그램의 결측은 표시 대체 글꼴의 cmap 으로 판정하지 않는다. 그 cmap 은
        // 호스트마다 다르고 fresh WASM 에는 없어 Native 와 조판이 갈린다.
        // HWP3의 원본 전각 글머리표는 그 폭을 보존한다.
        // 예찰방제 매뉴얼 10쪽의 한컴 2020/2024 Print는 U+2023도 한컴바탕의 삼각
        // 글리프로 공급한다. 현대 저장본은 해당 프로그램 폭을 사용한다. 기존 보호
        // 보고서는 구형의 저장 조판을 유지한다. 표시용 대체를 등록한 Native와 WASM의
        // 삼각 기호에는 같은 저장 전진 계약을 적용한다.
        // 081226 최종보고서 100·105쪽의 한컴 2024 Print에서 한양신명조의
        // ∙(U+2219)는 Haansoft Batang CID 28, /W 500이다. 같은 글꼴 슬롯도
        // 인쇄 환경에 따라 원본 칸을 유지하므로 확인한 대체 프로그램만 따른다.
        let supplied_batang = style.glyph_fallback_advance_explicit
            && style
                .font_family
                .split_once(',')
                .is_some_and(|(_, chain)| css_primary_face(chain) == "Haansoft Batang");
        let use_hft_bullet_fallback = match chars[i] {
            '\u{2022}' | '\u{2219}' => {
                // 한컴 2020 Print: 한글 2010 계열 저장본의 기호 슬롯 굵은 •도
                // 한컴바탕으로 공급된다(지식재산 통계 보고서 133쪽, 12pt에서 5.16pt 전진).
                // 장평 90%, 자간 0%인 화학물질 보고서 91쪽의 굵은 기호는
                // 원본 칸을 유지한다. 구형의 추가 보정은 확인된 전각 장평·음수 자간에 한정한다.
                (style.hangul2024_layout
                    || (chars[i] == '\u{2022}' && style.explicit_batang_symbol_supplier())
                    || (style.legacy_hft_symbol_point
                        && style.bold
                        && style.ratio == 1.0
                        && style.letter_spacing < 0.0
                        && chars[i] == '\u{2022}')
                    // #10522의 2010 저장본 108쪽. 원본 한글 슬롯에 명시된
                    // 한컴바탕 대체가 한양신명조에 없는 글머리표를 공급한다.
                    // 독립 Print의 전진은 HBATANG의 474/1024em이다.
                    || (style.legacy_batang_bullet() && chars[i] == '\u{2022}'))
                    && !style.source_hwp3_hft_bold
                    && (!style.latin_slot_gulim_supply || style.explicit_batang_symbol_supplier())
                    && (supplied_batang
                        || (chars[i] == '\u{2022}' && !style.glyph_fallback_advance_explicit))
            }
            '\u{2023}' => style.modern_hft_triangle_advance,
            _ => false,
        };
        // 굵은 개요의 •도 같은 CID와 전진을 쓴다(한컴 2024 Print 95쪽).
        let hft_bullet_fallback = (use_hft_bullet_fallback
            && source_hft
            && !style.natural_program_metrics
            && (!style.bold || chars[i] == '\u{2022}')
            && !style.italic
            && latin.is_none()
            && original_glyph_face.map(String::as_str) == Some("한양신명조"))
        .then(|| font_metrics_data::find_metric_decision("Haansoft Batang", false, false))
        .flatten();
        let sinmyeongjo_symbol = source_hft
            && !style.natural_program_metrics
            && !style.italic
            && original_glyph_face.map(String::as_str) == Some("한양신명조");
        // 구형 HWP5의 반각 기호와 한글 2024에서 원본 기호를 그린 경우다.
        // #1180 26쪽의 Type3 U+2027은 /Widths 500이다.
        // 한컴바탕을 명시한 기호 슬롯은 구형 저장본에서도 실제 공급 폭을 쓴다.
        // 연구과제 목차 7쪽과 최종보고서 61쪽의 U+2027은 178/1024em이다(#10151).
        let saved_symbol_point_em = (sinmyeongjo_symbol
            && chars[i] == '\u{2027}'
            && ((style.legacy_hft_symbol_point && !supplied_batang)
                || (style.hangul2024_layout
                    && !style.source_hwp3_hft_bold
                    && (!style.glyph_fallback_advance_explicit
                        // 한컴 2024의 첫 대체가 HCI Poppy인 기호 슬롯은
                        // 한컴바탕으로 점을 그려도 원본 반각 셀을 유지한다.
                        || style.font_family.split_once(',').is_some_and(|(_, chain)|
                            css_primary_face(chain) == "HCI Poppy")))))
        .then_some(0.5);
        // 한컴 2024 Print 는 한컴바탕(HFT 가 아닌 선언)의 낫표 「」 와 겹낫표형 괄호 【】 를
        // 함초롬바탕 프로그램으로 그리고 그 전진(500/1000em)을 쓴다. 한컴 2020·2022 Print 는
        // 같은 글자를 Haansoft Batang 의 1em 으로 그린다.
        //  · `pdf/issue10187/pps_design_eval_guideline_comparison-2024.pdf`(Hwp 2024 13.0.0.564):
        //    「」 48개가 `HCRBatang`, 13pt 에서 「 원점 286.2 → 다음 한글 294.9(8.7px = 0.5em).
        //    굵은 9pt·자간 -10% 의 【 는 `HCRBatang-Bold` 로 90.5 → 95.9(0.5em × 0.9).
        //    같은 문서의 한글·숫자는 `Haansoft Batang` 으로 남는다.
        //  · 행정업무운영 편람: 2020·2022 Print 는 `Haansoft Batang` 1.0em,
        //    `…편람(최종)-2024.pdf`(Hwp 2024 13.0.0.3622)는 `HCRBatang-Bold` 0.5em.
        //  · 같은 PDF 6쪽 `자문․연구․용역` 의 한점 리더 ․ 도 `HCRBatang` 이고 13pt·자간 -5%
        //    에서 233.0 → 237.8(289/1000em × 0.95)이다. Haansoft Batang 의 좁은 폭이 아니다.
        // 저장 줄은 저장 당시 프로그램의 1em 으로 나눈 것이라 이 전진과 맞지 않는다
        // (`stored_rows_hold_resupplied_glyph`).
        let hancom2024_glyph_supplier = (latin.is_none() && hancom2024_resupplies_glyph(style, c))
            .then(|| font_metrics_data::find_metric_decision("HCR Batang", measured_bold, false))
            .flatten();
        // #7623: the original KoPub Dotum Light cmap lacks WHITE CIRCLE.
        // Independent Hancom 2020 Print uses HCR Batang (970/1000em).
        // A real glyph from an explicitly selected source program retains
        // ownership, and other symbol requests keep their usual fallbacks.
        let kopub_circle_supplier = (c == '\u{26AA}'
            && !source_hft
            && !style.bold
            && !style.italic
            && !style.glyph_fallback_advance_explicit
            && matches!(
                css_primary_face(measured_family),
                "KoPub돋움체 Light" | "KoPubDotum Light" | "KoPub Dotum Light" | "KoPubDotumLight"
            )
            && !style.selected_primary_font_program.is_some_and(|identity| {
                style
                    .native_otf_metrics
                    .as_ref()
                    .is_some_and(|font| font.glyph_program_matches(c, &identity))
            }))
        .then(|| font_metrics_data::find_metric_decision("HCR Batang", false, false))
        .flatten();
        // 아동정책 보고서(2018 저장) 28쪽은 2020·2024 Print 모두 첫 굵은
        // en dash를 한컴바탕으로 인쇄했다. 원본 프로그램이 확인된 슬롯은 보존한다.
        let dash_supplier = (c == '\u{2013}'
            && sinmyeongjo_symbol
            && ((style.bold
                && (style.hangul2024_layout || style.modern_hft_triangle_advance)
                && !style.glyph_fallback_advance_explicit
                && !style
                    .native_otf_metrics
                    .as_ref()
                    .is_some_and(|font| font.primary_has_glyph(c) == Some(true)))
                // 기호 슬롯을 한컴바탕이 공급한다고 선언한 2020 인쇄 환경은 U+2027 처럼
                // 보통체 en dash 도 그 프로그램으로 그리고 441/1024em 전진한다
                // (지방공기업 사업별예산제도 보고서 8·183·185쪽, 14.08px 칸에서 6.05px).
                || (supplied_batang && !style.hangul2024_layout && !style.bold)))
            .then(|| font_metrics_data::find_metric_decision("Haansoft Batang", false, false))
            .flatten();
        // HFT 한양신명조에는 U+00AD가 없다. 농촌행정 13쪽의 2020 인쇄본은
        // 본문 리터럴만 한컴바탕으로 공급하며 줄 끝 제어는 별도로 처리한다.
        let literal_hyphen_supplier = (c == '\u{00AD}'
            && sinmyeongjo_symbol
            && !style.hangul2024_layout
            && !style.bold
            && !style.glyph_fallback_advance_explicit)
            .then(|| font_metrics_data::find_metric_decision("Haansoft Batang", false, false))
            .flatten();
        let glyph_supplier = hft_bullet_fallback
            .or(literal_hyphen_supplier)
            .or(dash_supplier)
            .or(hancom2024_glyph_supplier)
            .or(kopub_circle_supplier);
        // 기호 슬롯 한양신명조의 반각 사각형 `￭`(U+FFED): 한컴 2024(와 2022) Print 는
        // 한양신명조 HFT 프로그램으로 1em 을 그린다(#9217 표본 2024 Print 10·14쪽,
        // `deferred_takeplace_fill_ahead-2024.pdf` 18쪽 9.47pt @ 9.5pt). 한컴 2020 Print 는
        // 같은 글자를 Haansoft Batang 대체로 반각에 그린다(같은 두 문서의 엔진 2020
        // 재출력, 1191000 122쪽). 그래서 2024 조판 세대에서만 원본 칸 1em 을 쓰고 나머지는
        // 반각 형식 폭을 따른다(#10359).
        //
        // 원형 기호 `∘`(U+2218)·`∙`(U+2219)도 같은 세대 규칙이다. 한컴 2022·2024 Print 는
        // 원본 HFT 프로그램으로 1em 을 전진한다(평가결과서 2022 Print, mode4 최종보고서
        // 2024 Print 319쪽의 굵은 `∙` 포함). 공식 한컴 2020 Print(11.0.0.9172)는 Haansoft
        // Batang 으로 그리고 그 반각 전진을 쓴다(1191000 143쪽 `∙` 9pt 4.56pt, 로드맵 연구
        // 44쪽 `∘` 재출력)(#10371).
        // 2020 세대의 굵은 원형 기호는 독립 Print 근거가 없어 원본 칸을 유지한다.
        // HWP3 원본(과 그 변환본)의 HFT 슬롯은 한컴 2020 도 원본 프로그램으로 1em 을
        // 전진한다(SO-SUEOP 엔진 2020 재출력 26·31쪽 `∙` 7.92pt @ 7.92pt, 이름 없는 Type3).
        // `•` 대체 판정과 같은 `source_hwp3_hft_bold` 원본 계약으로 구분한다.
        let round_marker = matches!(chars[i], '\u{2218}' | '\u{2219}');
        // 한/글 2007 HWP5의 음수 자간 원형 기호는 한컴 2020 Print에서도
        // 원본 칸으로 전진한다(농업직업교육 보고서 198·476·485쪽).
        let saved_round_marker_em = (sinmyeongjo_symbol
            && round_marker
            && style.preserve_hwp2007_hft_round_marker
            // 인쇄 환경이 이 슬롯의 공급자를 한컴바탕으로 선언하면 그 프로그램의 폭이다
            // (문서 #879 36쪽: 11pt·장평 95%·자간 -5% 의 `∙` 6.5px).
            && !style.explicit_batang_symbol_supplier()
            // 본문에 붙인 표지와 달리 뒤에 띄어쓰기가 있는 독립 기호는
            // 2020 인쇄의 한컴바탕 반각 폭을 따른다(기호와 공백 합계 한 칸).
            && chars.get(i + 1) != Some(&' ')
            && style.letter_spacing < 0.0)
            .then_some(1.0);
        let hangul2024_square_em = if style.hangul2024_layout {
            // 지정된 공급자가 실제로 선택된 원형 기호만 그 프로그램의 폭을 쓴다.
            (sinmyeongjo_symbol
                && (chars[i] == '\u{FFED}' && !style.bold
                    // #1180 한글 2024 인쇄본의 원본 □는 Type3 전각이다.
                    || (chars[i] == '\u{25A1}'
                        && !style.bold
                        && !style.source_hwp3_hft_bold
                        && !style.glyph_fallback_advance_explicit)
                    || (round_marker && glyph_supplier.is_none())))
            .then_some(1.0)
        } else {
            (sinmyeongjo_symbol && round_marker && !style.bold && !style.source_hwp3_hft_bold)
                .then(|| font_metrics_data::find_metric_decision("Haansoft Batang", false, false))
                .flatten()
                .and_then(|supplier| {
                    supplier
                        .metric
                        .get_width(chars[i])
                        .map(|width| f64::from(width) / f64::from(supplier.metric.em_size))
                })
        };
        // #10522 시설오염 보고서 192·222쪽 한컴 2020 Print. 기호 슬롯 한양중고딕
        // ⌜·⌟는 대체 글리프 잉크와 별도로 각각 한 글자 칸(장평·자간 적용 전)을
        // 점유한다. 반각 추정은 저장된 법령 인용 줄을 바꾼다.
        let stored_corner_quote = (source_hft
            && !style.hangul2024_layout
            && !style.natural_program_metrics
            && matches!(chars[i], '\u{231c}' | '\u{231f}')
            && original_glyph_face
                .is_some_and(|face| matches!(face.as_str(), "한양중고딕" | "한양신명조")))
        .then_some(1.0);
        // 바탕(TTF) 슬롯의 ⌜·⌟도 2020 인쇄본에서 한 글자 칸이다(문서 이슈 #785 515쪽: 10pt·
        // 장평 90·자간 −4 의 `⌜인정품⌟` 다섯 글자가 43.57pt 로 글자마다 8.71pt).
        let batang_corner_quote = (!source_hft
            && !style.hangul2024_layout
            && !style.natural_program_metrics
            && matches!(chars[i], '\u{231c}' | '\u{231f}')
            && matches!(css_primary_face(measured_family), "바탕" | "Batang"))
        .then_some(1.0);
        // #10522 133쪽 한컴바탕으로 공급된 한컴 인용부호 두 칸은 11.04pt의
        // 원점 간격과 같은 전각이다. 원본 줄 보존 시에도 반각 추정으로 축소하지 않는다.
        let stored_batang_quote = (style.hangul_declares_batang_substitute
            && !style.hangul2024_layout
            && !style.natural_program_metrics
            && matches!(chars[i], '\u{f0850}' | '\u{f0851}')
            && matches!(
                css_primary_face(&style.font_family),
                "한컴바탕" | "Haansoft Batang"
            ))
        .then_some(1.0);
        let original_glyph_em = implicit_symbol_em
            .or(stored_corner_quote)
            .or(batang_corner_quote)
            .or(stored_batang_quote)
            .or(saved_symbol_point_em)
            .or(saved_round_marker_em)
            .or(hangul2024_square_em)
            .or_else(|| {
                glyph_supplier.and_then(|supplier| {
                    supplier
                        .metric
                        .get_width(c)
                        .map(|width| f64::from(width) / f64::from(supplier.metric.em_size))
                })
            })
            .or_else(|| {
                // 한컴 2024 Print의 굵은 HCI Poppy는 /Widths와 실제 TJ 전진이 다르다.
                // 원본 프로그램을 선언한 ASCII 글리프에 6·10쪽의 원점 간격을 쓴다.
                if style.hangul2024_layout
                    && source_hft
                    && !style.source_hwp3_hft_bold
                    && style.bold
                    && !style.italic
                    && original_glyph_face.map(String::as_str) == Some("HCI Poppy")
                {
                    match c {
                        '(' | 'I' => Some(0.336),
                        ')' => Some(0.328),
                        'K' => Some(0.720),
                        'O' => Some(0.784),
                        'S' => Some(0.528),
                        _ => None,
                    }
                } else {
                    None
                }
            })
            .or_else(|| {
                // #10507: 혼합 한글·영문 슬롯의 한컴 2020 굵은 HCI Poppy 슬래시는
                // 대체 글리프를 쓰면서 605/1000em 전진한다. 단일 원본 프로그램의
                // 굵은 151/512em(#8160)과 명시 TTF·한컴 2024 규칙은 유지한다.
                (!style.hangul2024_layout
                    && style.source_latin_slot_differs
                    && source_hft
                    && !style.source_hwp3_hft_bold
                    && style.bold
                    && !style.italic
                    && chars[i] == '/'
                    && original_glyph_face
                        .map(String::as_str)
                        .unwrap_or_else(|| css_primary_face(measured_family))
                        == "HCI Poppy")
                    .then_some(0.605)
            })
            .or_else(|| {
                original_glyph_face.and_then(|face| {
                    // 표시용 Unicode로 바꾸기 전의 원본 프로그램 hit를 먼저 소비한다.
                    // source 결측일 때만 기존 표시 글리프의 확인된 폭으로 내려간다.
                    let original_character = chars[i];
                    source_hft
                        .then(|| {
                            font_metrics_data::declared_hft_glyph_advance_em(
                                face,
                                style.bold,
                                style.italic,
                                original_character,
                            )
                        })
                        .flatten()
                        .or_else(|| {
                            // 합성 굵기의 작은따옴표도 원본 정체의 폭을 유지한다.
                            font_metrics_data::declared_original_glyph_advance_em(
                                face,
                                style.bold && !hanyang_fallback_ink,
                                style.italic,
                                original_character,
                            )
                        })
                        .or_else(|| {
                            font_metrics_data::declared_original_glyph_advance_em(
                                face,
                                style.bold,
                                style.italic,
                                c,
                            )
                        })
                })
            });
        // 본문에 직접 적은 상자 그리기 글자다. `kopub_symbol_advances` 는 한컴 PUA 의 표시
        // 대체와 갈리지 않아 이 블록을 뺐으므로, 원문이 그 글자일 때만 여기서 폭을 정한다.
        let kopub_direct_em = (original_glyph_em.is_none() && !source_hft && chars[i] == c)
            .then(|| kopub_box_drawing_em(css_primary_face(measured_family), c))
            .flatten();
        let original_glyph_em = original_glyph_em.or(kopub_direct_em);
        // 기호 슬롯의 HFT 는 표시용 TTF 가 아니라 원 프로그램의 기호 묶음이 전진을 정한다.
        let hft_symbol_advance = (original_glyph_em.is_none()
            && source_hft
            && latin.is_none()
            && !style.natural_program_metrics)
            .then(|| {
                style
                    .hft_symbol_program
                    .advance(chars[i], style.hangul2024_layout)
            })
            .flatten();
        let original_glyph_em = original_glyph_em
            .or(hft_symbol_advance.map(|advance| advance.em))
            .or(verified_non_hft_em);
        let mut embedded = if let Some(em) = original_glyph_em {
            EmbeddedWidthDecision {
                width_px: Some(quantize_hwp_px(font_size * em)),
                em_fraction: Some(em),
                // 다른 프로그램이 그린 기호는 HFT 본문의 굵기 전진을 빌리지 않는다.
                width_source: if hft_symbol_advance.is_some() && c == '\u{2024}' {
                    // 전각 한점 리더의 잉크(`fullwidth_onepoint_ink`)와 굵기 전진은 이 공통
                    // 전각 결정을 소비한다.
                    "heuristicFullwidth"
                } else if implicit_symbol_em.is_some()
                    || hft_symbol_advance.is_some_and(|advance| !advance.own_bold_tracking)
                {
                    "implicitSymbolProgram"
                } else if glyph_supplier.is_some() {
                    "metricGlyphFallback"
                } else {
                    "measuredOriginalGlyph"
                },
                metric: glyph_supplier,
                character_match: "hit",
            }
        } else {
            measure_char_width_embedded_decision_for_font(
                measured_family,
                measured_bold,
                style.italic,
                metric_character,
                font_size,
                latin.map_or(style.font_metric_trusted, |l| l.font_metric_trusted),
                latin.is_none() && style.hft_hangul_face,
                regular_bold_advance,
            )
        };
        // 한컴 전용 괘선 조각은 표시할 때만 유니코드 괘선을 빌린다. 함초롬 글꼴이 가진 같은
        // 모양 기호의 폭은 원문 글자의 폭이 아니므로 확인된 반각 전진을 유지한다(#7017).
        if original_glyph_em.is_none()
            && c != chars[i]
            && matches!(c, '\u{2500}'..='\u{257F}')
            && embedded
                .metric
                .is_some_and(|found| matches!(found.metric.name, "HCR Batang" | "HCR Dotum"))
        {
            embedded.width_px = None;
            embedded.em_fraction = None;
            embedded.width_source = "metricCharacterMiss";
            embedded.character_match = "miss";
        }
        if original_glyph_em.is_none() && metric_character != c && embedded.width_px.is_some() {
            embedded.width_source = "canonicalHangulMetric";
            measurement_character = Some(metric_character);
        }
        if let Some((glyph, em, fallback)) = old_glyph_metric {
            embedded.width_px = Some(quantize_hwp_px(font_size * em));
            embedded.em_fraction = Some(em);
            embedded.width_source = if let Some(metric) = fallback {
                embedded.metric = Some(metric);
                "declaredOldHangulFallbackMetric"
            } else {
                "sourceOldHangulMetric"
            };
            embedded.character_match = "hit";
            measurement_character = Some(glyph);
        }
        // H2HDRM 6.00의 마침표는 248/1024em이다. 같은 이름의 1.00 버전은
        // 213/1024em이며 2024 Print는 이 폭을 쓴다. 줄 채움과 그리기에 같은 폭을 쓴다.
        if !style.hangul2024_layout
            && c == '.'
            && !style.bold
            && !style.italic
            && is_headline_print_face(measured_family)
            && (chars.len() == 1
                || i.checked_sub(1).and_then(|previous| chars.get(previous)) == Some(&'.')
                || chars.get(i + 1) == Some(&'.'))
        {
            let em = 248.0 / 1024.0;
            embedded.width_px = Some(quantize_hwp_px(font_size * em));
            embedded.em_fraction = Some(em);
            embedded.width_source = "headlinePrintPeriod";
        }
        if headline_600 {
            if let Some(units) = headline_600_advance(c) {
                let em = f64::from(units) / 1024.0;
                embedded.width_px = Some(quantize_hwp_px(font_size * em));
                embedded.em_fraction = Some(em);
                embedded.width_source = "headlinePrintAdvance";
            }
        }
        if let Some(em) = contextual_advance {
            // 기본 cmap 글자의 hmtx가 아닌 실제 GSUB 결합형·합자의 전진을 소비한다.
            embedded.width_px = Some(quantize_hwp_px(font_size * em));
            embedded.em_fraction = Some(em);
            embedded.width_source = "sourceContextualMetric";
        }
        // 기준 파일의 결측은 같은 이름의 현재 프로그램 결측을 뜻하지 않는다.
        // 실제 주 프로그램의 hit를 확인한 경우 뒤 후보의 cmap이나 정적 결측으로
        // 공급자를 바꾸지 않는다. 기존 원본 폭·HFT 전진 계약은 그대로 소비한다.
        let supplied_primary_hit = measured_family
            == latin.map_or(&style.font_family, |slot| &slot.font_family)
            && latin
                .map_or(style.native_otf_metrics.as_ref(), |slot| {
                    slot.native_otf_metrics.as_ref()
                })
                .is_some_and(|font| font.primary_has_glyph(c) == Some(true));
        // HMKMM_MAC.TTF(휴먼명조)의 cmap 에는 U+00AD 가 없다. 이름이 같은 HMKMM.TTF 는 1em 칸을 갖지만
        // 한/글은 그 글리프를 쓰지 않으므로 공급한 프로그램의 유무를 묻지 않는다. HFT 로 선언한 문서 #788 4·6쪽의
        // 줄 첫 `­ 대형`을 한컴 2020 Print 는 Haansoft Batang 으로 그리고 14pt 에서
        // 7.04px(387/1024em) 나아간다.
        let human_soft_hyphen = c == '\u{00AD}'
            && latin.is_none()
            && !style.bold
            && !style.italic
            && !style.hangul2024_layout
            && matches!(
                css_primary_face(measured_family),
                "휴먼명조"
                    | "HumanMyeongJo"
                    | crate::renderer::legacy_font_advances::HUMAN_HFT_METRIC_FACE
            );
        // H2GTRM.TTF(0b18f81f…96d5)의 U+0060은 cmap과 hmtx에 있지만
        // 윤곽이 비어 있다. 한컴 2020 Print(73498 7쪽)는 세 곳 모두
        // 한컴바탕으로 그린다. 12pt·자간 -5%에서 전진은 6.36pt이다.
        let empty_grave = human_soft_hyphen
            || c == '`'
                && !source_hft
                && !style.bold
                && !style.italic
                && !style.natural_program_metrics
                && !style.glyph_fallback_advance_explicit
                && font_metrics_data::find_metric(css_primary_face(measured_family), false, false)
                    .is_some_and(|found| found.metric.name == "HYGothic-Medium");
        // [#8480] 윤명조320이 한컴바탕을 대체 글꼴로 선언한 경우다.
        // 한컴 2024 Print의 10·20·22·40쪽과 한점 리더 15개에서
        // HBATANG의 해당 글리프와 전진을 확인했다. 기호 슬롯 선언만으로
        // 원본을 TTF로 간주하거나 확인하지 않은 기호에 확장하지 않는다.
        let yoon_symbol = matches!(c, '․' | '※' | '∼' | '‧')
            && style.batang_substitute
                == symbol_slot_supply::BatangSubstituteSource::YoonMyeongjo320
            && embedded.width_px.is_none()
            && !supplied_primary_hit
            && latin.is_none()
            && !source_hft
            && !style.hft_hangul_face
            && !style.hft_fullwidth_dot
            && !style.bold
            && !style.italic
            && !style.natural_program_metrics
            && !style.glyph_fallback_advance_explicit
            // 대체 글꼴은 원본 선언에서 확인했다. 표시용 치환은 측정 이름에
            // 첫 글꼴만 남기므로 뒤 목록을 다시 요구하지 않는다.
            && css_primary_face(measured_family) == "-윤명조320";
        // 표시용 family로 내려가기 전에 원본 결측 기호의 검증된 공급 계약을
        // 해소한다. 표시 치환이 원본의 독립 Print 전진을 전각 추정으로 바꾸지 않는다.
        // HFT 원본은 대체 메트릭이 가리키는 TTF 프로그램을 쓰지 않으므로 그 cmap 결측이
        // 공급 근거가 아니다(#8619: `#세고딕` 기호 슬롯은 독립 Print 가 HFT 전각 점을 그린다).
        // HMFMMUEX.TTC 의 ExpoM-HM 에는 U+2024 가 없다. 이 글자를 한컴 2020 Print
        // (docs#646 9쪽 `공모․상장`)는 Haansoft Batang 으로 그린다.
        let expo_leader = c == '\u{2024}'
            && !source_hft
            && !supplied_primary_hit
            && latin.is_none()
            && !style.bold
            && !style.italic
            && matches!(css_primary_face(measured_family), "휴먼엑스포" | "Expo M");
        let fallback_face = if empty_grave || expo_leader || yoon_symbol {
            Some("Haansoft Batang")
        } else if embedded.width_px.is_none()
            && !supplied_primary_hit
            && latin.is_none()
            && !style.hft_hangul_face
            && !style.hft_fullwidth_dot
            && !style.source_font_is_hft
        {
            let explicit_glyph_primary = style
                .glyph_fallback_advance_explicit
                .then(|| css_primary_face(display_family));
            let allow_ttf_source_fallback = source_ttf
                && !style.italic
                && (explicit_glyph_primary.is_none() || style.metric_font_family.is_some());
            embedded.metric.and_then(|primary| {
                font_metrics_data::verified_missing_glyph_supplier(
                    primary.metric,
                    c,
                    allow_ttf_source_fallback,
                    explicit_glyph_primary,
                    style.hangul2024_layout,
                )
                .or_else(|| {
                    explicit_glyph_primary.is_none().then(|| {
                        symbol_slot_supply::missing_supplier(
                            primary.metric,
                            c,
                            style.hangul2024_layout,
                        )
                    })?
                })
            })
        } else {
            None
        };
        if let Some(metric) = fallback_face
            .and_then(|face| font_metrics_data::find_metric_decision(face, false, false))
        {
            if let Some(width) = metric.metric.get_width(c) {
                embedded = EmbeddedWidthDecision {
                    width_px: Some(quantize_hwp_px(
                        font_size * f64::from(width) / f64::from(metric.metric.em_size),
                    )),
                    em_fraction: Some(f64::from(width) / f64::from(metric.metric.em_size)),
                    width_source: "metricGlyphFallback",
                    metric: Some(metric),
                    character_match: "hit",
                };
            }
        }
        // 부분 표의 미수집은 글리프 부재가 아니다. 확인한 원본 폭이 없으면
        // 기존 표시 face의 폭을 보존한다. ASCII 밖의 전각 괄호도 반각으로 줄이지 않는다.
        if (c.is_ascii_graphic() || source_hft_metric)
            && embedded.width_source == "metricCharacterMiss"
            && measured_family != display_family
        {
            let display_metric = measure_char_width_embedded_decision_for_font(
                display_family,
                style.bold,
                style.italic,
                c,
                font_size,
                false,
                false,
                regular_bold_advance,
            );
            if display_metric.width_px.is_some() {
                embedded = display_metric;
                embedded.width_source = "unmeasuredSourceDisplayMetric";
            }
        }
        // 원본의 부분 메트릭이 없는 글리프는 검증된 표시 폴백의 폭을 유지한다.
        // 원본 표의 결측을 반각 휴리스틱으로 바꾸거나 다른 글리프 폭으로 채우지 않는다.
        let display_family = latin.map_or(&style.font_family, |l| &l.font_family);
        if embedded.width_px.is_none() && metric_family != display_family {
            let fallback = measure_char_width_embedded_decision_for_font(
                display_family,
                style.bold,
                style.italic,
                c,
                font_size,
                latin.map_or(style.font_metric_trusted, |l| l.font_metric_trusted),
                latin.is_none() && style.hft_hangul_face,
                regular_bold_advance,
            );
            if fallback.width_px.is_some() {
                embedded = fallback;
            }
        }
        // Paint에 전달한 선언 체인에서만 결측 글리프를 찾는다. 일반 OS 폴백이나
        // DB에 존재한다는 사실만으로 설치를 추정하지 않는다. 원 face의 hit와
        // HFT 폭 계약은 유지하고, fallback 자체에는 원 face의 HFT 규칙을 옮기지 않는다.
        // 호환 전진폭의 신뢰도와 실제 프로그램의 cmap 유무는 다른 정보다.
        // 폭 계약 전체를 TrueType으로 바꾸지 않고, paint와 같은 primary의
        // 확인된 결측만 다음 선언 face로 보낸다. HFT 명시 규칙은 아래에서 보호한다.
        let verified_primary_missing = !style.source_font_is_hft
            && !supplied_primary_hit
            && embedded.metric.is_some_and(|found| {
                // 맑은 고딕의 ⦁ 결측은 표시용 웹폰트로 치환해도 같다.
                // 공급자는 아래에서 명시한 순서와 실제 cmap을 따라 고른다.
                (metric_family == display_family
                    || (c == '⦁' && found.metric.name == "Malgun Gothic"))
                    // 새 줄의 굵은 맑은 고딕은 보통 굵기 표로 조회한다. 결측은 표시
                    // 굵기가 아니라 실제로 조회한 굵기의 프로그램에서 확인한다.
                    && (found.metric.bold == measured_bold || found.bold_fallback)
                    && found.metric.italic == style.italic
                    && font_metrics_data::verified_metric_has_glyph(found.metric, c) == Some(false)
            });
        // 표 전체를 신뢰하는지는 cmap 결측을 확인했는지와 별개의 계약이다.
        // KoPub처럼 별도 부분 표를 쓰는 face도 실제 프로그램의 결측을 조회하되,
        // HFT 원본이나 다른 측정 face의 계약을 표시 TTF의 cmap으로 대체하지 않는다.
        let verified_named_primary_missing = !style.source_font_is_hft
            && !supplied_primary_hit
            && measured_family == display_family
            && font_metrics_data::verified_named_program_has_glyph(
                measured_family,
                style.bold,
                style.italic,
                c,
            ) == Some(false);
        let verified_primary_missing = verified_primary_missing
            || verified_named_primary_missing
            // 실제 선택한 원본 프로그램의 cmap이 결측을 확인하고 호출자가
            // glyph 대체 공급자를 명시한 경우에도 같은 체인으로 전진을 구한다.
            // 표시용 OS 폴백이나 프로그램 미준비만으로 원본 결측을 추정하지 않는다.
            || (latin.is_none()
                && style.source_font_is_ttf
                && style.glyph_fallback_advance_explicit
                // 기존 문장부호의 Print 전진 계약은 glyph 공급과 별개다.
                && !is_narrow_punctuation(c)
                && style
                    .native_otf_metrics
                    .as_ref()
                    .is_some_and(|font| !font.has_glyph(c)))
            || (!style.source_font_is_hft
                && measured_family == display_family
                && KoPubFamily::from_primary(measured_family).is_some_and(|family| {
                    c as u32 <= 0xFFFF
                        && is_fullwidth_symbol(c)
                        && kopub_cjk_symbol_units(family, c).is_none()
                }));
        // 농업직업교육 보고서의 한컴 2020 Print는 한양중고딕에 없는
        // 아래 따옴표만 돋움으로 찍고, 해당 프로그램의 299/1024em을 쓴다.
        // 명시한 공급 체인을 사용하되 실제 주 프로그램이 가진 글리프는 보존한다.
        let junggothic_low_quote_uses_dotum = c == '\u{201A}'
            && source_hft
            && original_glyph_face.is_some_and(|face| face == "한양중고딕")
            && style.glyph_fallback_advance_explicit
            && !style
                .native_otf_metrics
                .as_ref()
                .is_some_and(|font| font.primary_has_glyph(c) == Some(true));
        // DB가 수집하지 않은 구간은 glyph 부재의 증거가 아니다. 확인한 프로그램의
        // cmap이 실제 결측을 입증한 경우만 다음 face로 측정한다. 나머지는 기존
        // backend 보충 측정에 남긴다. 선택기가 같은 regular 프로그램으로 faux bold를
        // 해소한 경우만 그 cmap을 소비하며, 다른 weight/style 프로그램의 부재는 추정하지 않는다.
        // 합성 좁은 기호 overlay의 폭 hit는 실제 glyph 공급의 증거가 아니다.
        // cmap 결측이 확인되면 paint와 같은 선언 공급자의 자연 전진을 우선한다.
        let verified_fallback_can_advance = verified_primary_missing
            // [#11058, #8153] 원문 기호가 이미 전진을 정한 경우, 표시용 문자에
            // 대한 대체 글꼴의 폭으로 덮어쓰지 않는다. 직접 입력한 문자는 그대로 잰다.
            && (chars[i] == c || implicit_symbol_em.is_none())
            // 인쇄본에서 확인한 KoPub 괘선·블록 기호의 전진은 표시 체인의 다음 글꼴이 바꾸지 않는다.
            && kopub_direct_em.is_none()
            && !c.is_whitespace()
            && !style.hft_hangul_face
            && !style.hft_fullwidth_dot
            // 결측 글리프의 paint 공급과 한컴 호환 전진폭은 독립 계약이다.
            // 형식 미확인 슬롯의 한점 리더는 독립 Print의 전각 대체
            // 기호 폭을 보존한다. 원 프로그램의 확인된 cmap 결측도 명시적인
            // 공급 근거이며 부분 폭 표 전체의 신뢰도와 구별한다. HFT 보호는 위에서 유지한다.
            && (c != '\u{2024}'
                || verified_named_primary_missing
                || style.glyph_fallback_advance_explicit
                || latin.is_some()
                || latin.map_or(style.font_metric_trusted, |l| l.font_metric_trusted));
        if verified_fallback_can_advance || junggothic_low_quote_uses_dotum {
            let paint_family = crate::renderer::render_font_family_chain_for_weight(
                display_family,
                style.is_visually_bold(),
            );
            for family in paint_family.split(',').skip(1).map(str::trim) {
                if junggothic_low_quote_uses_dotum
                    && !matches!(css_primary_face(family), "Dotum" | "돋움")
                {
                    continue;
                }
                let fallback = measure_char_width_embedded_decision_for_font(
                    family,
                    style.bold,
                    style.italic,
                    c,
                    font_size,
                    false,
                    false,
                    regular_bold_advance,
                );
                if fallback.width_px.is_some()
                    && fallback.metric.is_some_and(|found| {
                        (found.metric.bold == style.bold || found.bold_fallback)
                            && found.metric.italic == style.italic
                            && font_metrics_data::verified_metric_has_glyph(found.metric, c)
                                == Some(true)
                    })
                {
                    // 생성한 paint 체인의 임시 문자열을 진단 결과에 빌려주지 않는다.
                    // 확인된 프로그램의 정적 DB 이름으로 같은 폭과 메트릭을 조회한다.
                    let program = fallback.metric.expect("확인한 대체 프로그램").metric.name;
                    embedded = measure_char_width_embedded_decision_for_font(
                        program,
                        style.bold,
                        style.italic,
                        c,
                        font_size,
                        false,
                        false,
                        regular_bold_advance,
                    );
                    embedded.width_source = "declaredGlyphFallbackMetric";
                    break;
                }
            }
        }
        // 행의 공통 측정 규칙으로 폭을 고르며 원문의 useFontSpace 속성을 바꾸지 않는다.
        // 일반 공백과 NBSP는 메트릭 조회 출처를 보존하고 명시한 글꼴 공백이 우선한다.
        if style.layout_half_space
            && matches!(c, ' ' | '\u{00A0}')
            && embedded.width_source != "metricHalfSpace"
        {
            embedded.width_px = Some(font_size * 0.5);
            embedded.em_fraction = Some(0.5);
            embedded.width_source = if embedded.metric.is_some() {
                "metricHalfSpace"
            } else {
                "heuristicHalfwidth"
            };
            embedded.character_match = if embedded.metric.is_some() {
                "hit"
            } else {
                "notApplicable"
            };
        }
        // 한양신명조의 굵은 한글·전각 bullet·【】와 기존 세대의 휴먼명조
        // 굵은 한글은 독립 Print에서 약 1.05em으로 전진한다.
        // 중첩 표 17쪽의 같은 휴먼명조 제목은 한컴 2020 Print에서 약 1.048em,
        // 한컴 2024 PDF에서 1em이다. 2024 호환 조판은 휴먼명조 1em을 사용한다.
        // native_program의 bold_advance와 별도 Bold 메트릭은 자체 전진을 소유한다.
        if style.hft_fullwidth_dot
            && style.bold
            && latin.is_none()
            && (('\u{AC00}'..='\u{D7A3}').contains(&c) || matches!(c, '\u{2022}' | '【' | '】'))
            && !matches!(
                style.metric_font_family.as_deref(),
                Some(
                    crate::renderer::legacy_font_advances::HUMAN_HFT_METRIC_FACE
                        | crate::renderer::legacy_font_advances::HUMAN_BOLD_DECORATION_METRIC_FACE
                        | crate::renderer::legacy_font_advances::HANYANG_HFT_METRIC_FACE
                )
            )
            && embedded.metric.is_some_and(|metric| {
                metric.bold_fallback
                    && match metric.metric.name {
                        "HanyangSinMyeongJo" => true,
                        "HumanMyeongJo" => {
                            !style.hangul2024_layout && ('\u{AC00}'..='\u{D7A3}').contains(&c)
                        }
                        _ => false,
                    }
            })
        {
            if let Some(width) = embedded.width_px {
                embedded.width_px = Some(quantize_hwp_px(width * 1.05));
                // 장치 격자 변환도 같은 HFT 프로그램의 보정된 전진을 쓴다.
                // px 폭만 바꾸면 원래 em 비율이 아래에서 그 보정을 덮어쓴다.
                embedded.em_fraction = embedded.em_fraction.map(|em| em * 1.05);
                embedded.width_source = "metricHftBoldAdvance";
            }
        }
        if let Some(w) = embedded.width_px {
            em_exact = embedded.em_fraction;
            (
                w,
                embedded.width_source,
                embedded.metric,
                embedded.character_match,
            )
        } else if let Some(w) = (c == '\u{318D}')
            .then(|| area_dot_fallback_width(&style.font_family, font_size))
            .flatten()
        {
            // 원 glyph의 확인된 전진이 없을 때만 기존 전각 계약을 사용한다.
            // KoPub의 900/1000em 같은 실제 폭 hit를 1em으로 덮어쓰지 않는다.
            (w, "areaDotFallback", None, "notApplicable")
        } else if cluster_len[i] <= 1 && is_unicode_halfwidth_form(c) {
            // [#6023] Halfwidth and Fullwidth Forms 블록(FF00–FFEF)에서
            // FF61–FFDC(｡｢｣､･·반각 가타카나·반각 한글 자모)와 FFE8–FFEE 는
            // 정의상 **반각**이다. is_cjk_char 의 블록 블랭킷이 이들을 전각
            // (1em)으로 오분류해 반각 낫표 ｢｣ 뒤가 전각 공백처럼 벌어졌다
            // (30269 1쪽 한글 2020 PDF 실측: ｢ 전진 7.9pt = 0.5em @ 15.95pt,
            // rhwp 16.0pt). 메트릭 DB 에 항목이 있으면 위 embedded 가 이긴다.
            (
                font_size * 0.5,
                "heuristicHalfwidthForm",
                embedded.metric,
                embedded.character_match,
            )
        // 원본 기호 슬롯의 한점 리더 공급자를 확인하지 못하면 전각 호환 폭을 쓴다.
        // 한양신명조 HFT의 Type3 전각 인쇄와 확인된 TrueType 공급자의 전진은
        // 원본 기호 슬롯 및 위의 글리프 공급 결과로 구분한다.
        } else if cluster_len[i] > 1
            // U+3000 is an ideographic (fullwidth) space. A missing glyph
            // metric must not turn it into an ASCII half-space: PDF lowering
            // fits CHARSHAPE ratio against this same advance, so doing that
            // doubles the saved space when Hancom uses its fullwidth glyph.
            // Explicit metric hits above, ASCII/NBSP and HWP figure-space
            // contracts remain unchanged.
            || c == '\u{3000}'
            // CJK 기호·문장부호의 전각 문자는 폭 표가 없더라도 반각으로 줄이지 않는다.
            // 독립 Print의 Haansoft Batang U+3001·3004·3008 등은 1em이며,
            // Unicode 폭 2인 문자만 받으므로 결합 부호와 중립 폭 U+303F는 제외한다.
            // 위에서 찾은 실제 글꼴 메트릭과 반각 형식의 전진은 그대로 우선한다.
            || ((('\u{3001}'..='\u{303F}').contains(&c)
                // 세로 호환기호도 원본 폭을 못 찾았다는 이유로 반각이 되지 않는다.
                // 독립 Print의 U+FE40과 대체 원 프로그램은 같은 1em을 소비한다.
                || ('\u{FE30}'..='\u{FE4F}').contains(&c))
                && unicode_width::UnicodeWidthChar::width(c) == Some(2))
            || is_cjk_char(c)
            || is_fullwidth_symbol(c)
            // 기저 한자 없이 홀로 놓인 이체자 선택자(U+E0100–E01EF)는 수정할 글자가 없어
            // 한컴 Print가 대체 글꼴의 glyph 0(빈 네모)을 1em 전진으로 찍는다
            // (`samples/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet.hwpx` 3쪽
            // s0:pi=35 머리: 바탕체 14pt run의 U+E0100을 Haansoft Batang `<0000>`으로
            // 찍고 다음 공백까지 117/117 단위 = 18.72px). 반각 폴백이면 줄 전체가 8px
            // 왼쪽으로 쏠린다. 전각 갈래는 캔버스 보충 측정(heuristicHalfwidth 전용)
            // 대상에서도 빠진다.
            // 소유자 없는 보충 사용자 영역 B 문자도 같은 glyph 0 을 1em 으로 찍는다.
            || is_hancom_print_glyph_zero(chars, i)
            // 한컴 Print의 HFT 기호 슬롯에서 원본 폭을 찾지 못한 ∼와 ※는
            // 전각으로 전진한다. 실제 글리프 메트릭이 있으면 위의 hit 또는
            // 아래의 준비된 OTF 전진이 우선한다.
            || (style.source_font_is_hft && matches!(c, '\u{223C}' | '\u{203B}'))
            // HFT 기호 슬롯의 ⦁(U+2981)도 전각으로 전진한다. 한/글 2020 Print는 한양중고딕
            // 글자모양의 ⦁를 한컴바탕 글리프로 찍고 1em 뒤에서 다음 글자를 시작한다
            // (`samples/issue7198/156403546_negative_spacing_host_after_table`: 13pt·자간 −5%
            // 에서 원점 간격 16.47px = 17.33 × 0.95, 14pt에서 17.75px = 18.67 × 0.95).
            // 한컴바탕이 없던 인쇄 기기의 PDF도 굴림 glyph 0을 같은 전진으로 찍었다.
            || (style.source_font_is_hft && c == '\u{2981}')
            // 한양신명조 이름의 괘선 기호는 같은 이름의 CID TrueType 동반 글꼴이 1em(/W 1000)으로
            // 찍는다. 근거와 굵기 전진 제외는 `is_hanyang_companion_box_drawing`에 둔다.
            || crate::renderer::legacy_font_advances::is_hanyang_companion_box_drawing(
                style, latin, c,
            )
            || (latin.is_none() && embedded.metric.is_some() && c == '\u{2024}')
        {
            (
                font_size,
                "heuristicFullwidth",
                embedded.metric,
                embedded.character_match,
            )
        } else if is_narrow_punctuation(c)
            || is_narrow_paren_for_font(latin.map_or(&style.font_family, |l| &l.font_family), c)
        {
            (
                font_size * 0.3,
                "heuristicNarrow",
                embedded.metric,
                embedded.character_match,
            )
        } else {
            (
                font_size * 0.5,
                "heuristicHalfwidth",
                embedded.metric,
                embedded.character_match,
            )
        }
    };
    // Prepared backend evidence replaces only unverified width guesses, never
    // authentic DB glyph advances or explicit HWP rules. Collection and layout
    // share this eligibility decision; synthetic PUA boxes remain shapes.
    let dash_leader = is_dash_leader_run(chars, i);
    let source_ttf = latin.map_or(style.source_font_is_ttf, |slot| slot.source_font_is_ttf);
    // 원본 폭 표가 없는 HFT 전각 글자의 굵기 전진은 표시용 OTF의
    // intrinsic 전진과 별개다. 공급 뒤 width_source가 nativeOtf로 바뀌어도
    // 공급 전의 꾸밈 소유를 보존한다. 자연 전진을 직접 선택한 세션과
    // 원본 family 주소가 없는 합성 스타일은 이 소유를 추정하지 않는다.
    let inferred_hft_fullwidth = !style.natural_program_metrics
        && !source_ttf
        && latin.map_or(style.source_font_is_hft, |slot| slot.source_font_is_hft)
        && latin.map_or(!style.font_family.trim().is_empty(), |slot| {
            !slot.font_family.trim().is_empty()
        })
        && width_source == "heuristicFullwidth";
    // 원래 슬롯의 전진폭을 유지하는 한양신명조→굴림 대체 Print에서는 굵게를
    // 윤곽에만 반영한다. 같은 sample16 원본을 두 환경에서 인쇄하면 굴림 CID
    // 숫자와 원본 Type3 숫자로 갈리므로, 선택된 프로그램을 기준으로 구분한다.
    let hanyang_ascii_ink = c.is_ascii_graphic()
        && latin.map_or(style.metric_font_family.as_deref(), |slot| {
            slot.metric_font_family.as_deref()
        }) == Some(crate::renderer::legacy_font_advances::HANYANG_HFT_METRIC_FACE);
    let hanyang_gulim_ascii_ink = hanyang_ascii_ink
        && css_primary_face(latin.map_or(&style.font_family, |slot| &slot.font_family)) == "Gulim";
    // 명시적으로 선택한 자연 전진은 화면과 인쇄에서 동일하게 소비한다.
    // 선언된 TTF 유형과 폭 표의 hit만으로 기존 leader를 자연 전진으로 승격하지
    // 않는다. 특히 유형 미상 원본을 HWPX로 저장해 TTF로 표기해도 폭은 같아야 한다.
    // 굴림으로 인쇄한 한양신명조의 연속 하이픈도 단일 글자와 같은
    // 원본 전진을 쓴다. 줄 나눔과 그리기에서 같은 폭을 유지한다.
    // 원본 HFT 한양중고딕의 연속 하이픈은 한 글자와 같은 원본 폭(518/1000em)으로
    // 나아간다(문서 이슈 #328 22쪽 신구 조문 대비표의 줄표, 한/글 2020 Print).
    let hanyang_gothic_hft_dash = latin
        .map_or(style.source_font_is_hft, |slot| slot.source_font_is_hft)
        && character_match == "hit"
        && width_source == "embeddedMetric"
        && metric.is_some_and(|found| found.metric.name == "한양중고딕 (HFT)");
    // HCI Poppy도 같다. 문서 #879 6·7쪽 목차의 11pt 연속 하이픈(장평 95%·자간 -5%)은
    // 굴림 윤곽으로 찍히고 원점 간격은 HFT 전진 170/512em의 27.3~27.5(1/600인치)이다.
    let poppy_gulim_leader = dash_leader
        && latin.map_or(style.metric_font_family.as_deref(), |slot| {
            slot.metric_font_family.as_deref()
        }) == Some("HCI Poppy")
        && css_primary_face(latin.map_or(&style.font_family, |slot| &slot.font_family)) == "Gulim";
    let clamp_dash_leader = dash_leader
        && !hanyang_gulim_ascii_ink
        && !hanyang_gothic_hft_dash
        && !poppy_gulim_leader
        && !(style.natural_program_metrics
            && character_match == "hit"
            && width_source == "embeddedMetric");
    // Native paint와 동일한 OTF의 글리프를 우선 사용한다. 다만 독립 Print와
    // 원본 HFT로 확인한 전진은 표시용 프로그램의 hmtx와 별도의 조판 계약이다.
    let verified_source_advance = matches!(
        width_source,
        "measuredOriginalGlyph" | "implicitSymbolProgram" | "verifiedSourcePua"
    ) || (width_source == "metricGlyphFallback"
        && matches!(c, '\u{2022}' | '\u{26AA}' | '\u{00AD}' | '`'))
        || (style.source_font_is_hft
            && character_match == "hit"
            && width_source == "embeddedMetric"
            && metric.is_some_and(|found| {
                font_metrics_data::is_verified_original_hft_advance(found.metric, c)
            }));
    let otf_metrics = latin.map_or(style.native_otf_metrics.as_ref(), |slot| {
        slot.native_otf_metrics.as_ref()
    });
    let otf_advance = if !source_ttf
            && cluster_len[i] <= 1
            && !dash_leader
            && !c.is_whitespace()
            && !c.is_control()
            && !verified_source_advance
            // HFT 원본 기호를 Unicode 표시 기호로 치환한 경우, 표시용
            // OTF의 전진은 원본 기호의 전진과 다를 수 있다. 원본 PUA
            // 공급자가 확인된 경우에는 위에서 원문을 유지하므로 제외되지 않는다.
            && !(style.source_font_is_hft && c != chars[i])
    {
        otf_metrics.and_then(|font| font.advance_em(c))
    } else {
        None
    };
    // 명시한 TrueType 프로그램의 한글 음절은 실제 글꼴의 전진 계약을 쓴다.
    // 고정폭 글꼴은 전각 격자를, 비례폭 글꼴은 음절별 hmtx를 사용한다.
    let selected_hangul_advance = style.natural_program_metrics
        && !verified_source_advance
        && ('\u{AC00}'..='\u{D7A3}').contains(&c);
    // 일반 설정에서는 내장 폭 표를 보존하고, 추정 폭만 확인된 프로그램으로 대체한다.
    let ttf_advance = if (source_ttf
        || otf_metrics.is_some_and(|font| font.uses_original_truetype()))
        && cluster_len[i] <= 1
        && !dash_leader
        && !c.is_whitespace()
        && !c.is_control()
        && (selected_hangul_advance
            || matches!(
                width_source,
                "heuristicHalfwidth" | "heuristicNarrow" | "heuristicFullwidth"
            )) {
        otf_metrics.and_then(|font| {
            if selected_hangul_advance {
                font.selected_ttf_hangul_advance_em(c)
            } else {
                font.source_ttf_advance_em(c)
            }
        })
    } else {
        None
    };
    let (base_width_raw, width_source) = if let Some(em) = otf_advance {
        em_exact = Some(em);
        (font_size * em, "nativeOtf")
    } else if let Some(em) = ttf_advance {
        em_exact = Some(em);
        (font_size * em, "nativeTrueType")
    } else {
        (base_width_raw, width_source)
    };
    let supplement = (allow_supplemental
        && super::super::supplemental_metrics::accepts_prepared_glyph_advance(width_source)
        && !(style.source_font_is_hft && c != chars[i])
        && !dash_leader
        && !c.is_whitespace()
        && !c.is_control()
        && crate::renderer::enclosed_pua(c).is_none())
    .then(|| {
        let snapshot = style.supplemental_metrics.as_ref()?;
        snapshot.lookup(snapshot.context(), style, c)
    })
    .flatten();
    let supplemented = supplement.is_some();
    let (base_width_raw, width_source) = if let Some(entry) = supplement {
        (entry.natural_advance_px(), entry.width_source())
    } else if let Some((em, source)) =
        visible_missing_glyph_fallback_advance(style, c, width_source, purpose)
    {
        em_exact = Some(em);
        (font_size * em, source)
    } else {
        (base_width_raw, width_source)
    };
    let base_width_px = if clamp_dash_leader {
        base_width_raw.min(font_size * 0.3)
    } else {
        base_width_raw
    };
    // 별도 암묵적 기호 프로그램의 전진은 본문 HFT 꾸밈이 소유하지 않는다.
    // 독립 Print의 반각 이중선처럼 같은 run 안에서도 공급 프로그램이 다르면
    // 본문용 굵기 자간을 빌리지 않는다. 준비된 원 PUA 프로그램·본문 글리프와
    // 리터럴 Unicode 문자는 기존의 자기 프로그램 계약을 유지한다.
    // 독립 2024 Print의 한양신명조 동반 글꼴은 숫자·구두점의 굵기를
    // 윤곽에만 적용한다. 실제 선택한 CFF가 그 글자의 전진을 공급할 때
    // Native에도 브라우저와 같은 전진을 사용한다. 원본 HWP3와 선택 신원이
    // 없는 기존 인쇄 환경의 Type3 굵기 전진은 유지한다.
    let hanyang_cff_companion_ink = (hanyang_ascii_ink
        || (c == '·'
            && latin.map_or(style.metric_font_family.as_deref(), |slot| {
                slot.metric_font_family.as_deref()
            }) == Some(crate::renderer::legacy_font_advances::HANYANG_HFT_METRIC_FACE)))
        && !style.source_hwp3_hft_bold
        && otf_advance.is_some()
        && latin
            .map_or(style.selected_primary_font_program, |slot| {
                slot.selected_primary_font_program
            })
            .filter(|identity| {
                (identity.is_browser_local() && hanyang_ascii_ink) || style.hangul2024_layout
            })
            .is_some_and(|identity| {
                otf_metrics.is_some_and(|font| font.glyph_program_matches(c, &identity))
            });
    let include_hft_bold_tracking = purpose != AdvancePurpose::GlyphFit
        && width_source != "implicitSymbolProgram"
        && !hanyang_fallback_ink
        && !hanyang_gulim_ascii_ink
        && !hanyang_cff_companion_ink
        && !crate::renderer::legacy_font_advances::uses_hanyang_bracket_ink_without_tracking(
            style, latin, c,
        )
        && !crate::renderer::legacy_font_advances::is_hanyang_companion_box_drawing(
            style, latin, c,
        );
    // 원본 HFT의 굵기는 intrinsic 글리프 폭을 바꾸지 않고 약0.05em의
    // 추가 전진을 준다. 독립 Print 22행의 굵기·크기·자간 대조를 따른다.
    // 표시용 TTF의 bold 메트릭이나 배분 자간과 구분하고 원본 자간을 함께 소비한다.
    // 꾸밈 전진을 확인한 원본 선언을 이 장비가 다른 표시 글꼴로 그려도 한글 음절의
    // 전진은 원본 프로그램의 것이다. 한컴은 그 HFT 프로그램을 직접 가지고 있다.
    // 환경이 이 선언의 프로그램을 신원까지 지정했거나 원본 이름으로 공급한 프로그램이면
    // 그 프로그램의 검증 여부가 앞선다. 다른 이름으로 빌려 온 표시 글꼴은 전진을 소유하지 않는다.
    let declared_hangul_tracking = ('가'..='힣').contains(&c)
        && latin
            .map_or(style.selected_primary_font_program, |slot| {
                slot.selected_primary_font_program
            })
            .is_none()
        && !otf_metrics.is_some_and(|font| font.named_as_verified_hft())
        && latin.map_or(style.source_verified_hft_bold_tracking, |slot| {
            slot.source_verified_hft_bold_tracking
        });
    // 한양견명조는 원본 HFT 없이 HY견명조로 그려도 전진폭의 소유자는 원본이다. 한컴 2020
    // Print(#10523 13pt, 문서 #629 15pt)의 음절 전진은 표시 글꼴과 무관하게 0.05em 더 넓다.
    // HY견명조처럼 이미 굵은 표시 글꼴은 획을 덧그리지 않지만 이 전진은 그대로 남는다.
    let hanyang_gyeonmyeong_syllable = latin.is_none()
        && ('가'..='힣').contains(&c)
        && style.source_verified_hft_bold_tracking
        && style.metric_font_family.as_deref().map_or_else(
            // 인쇄 환경이 표시 글꼴을 다시 고르면 측정 이름이 비고 표시 이름에 원본이 남는다.
            || style.font_family.split(',').next().map(str::trim) == Some("한양견명조"),
            |face| face == "한양견명조",
        );
    // 같은 원본 글꼴의 굵은 영문·숫자·괄호도 글자마다 0.05em을 더 나아간다. 문서 #788 40·41쪽
    // 17pt 제목의 한컴 2020 Print: `G` 19.52px, `I` 9.76px, 숫자 13.88px(보통 폭보다 1.13px 넓다).
    let hanyang_gyeonmyeong_ascii = c.is_ascii_graphic()
        && latin.map_or_else(
            || {
                style.source_verified_hft_bold_tracking
                    && style.metric_font_family.as_deref().map_or_else(
                        || style.font_family.split(',').next().map(str::trim) == Some("한양견명조"),
                        |face| face == "한양견명조",
                    )
            },
            |slot| {
                slot.source_verified_hft_bold_tracking
                    && slot.metric_font_family.as_deref() == Some("한양견명조")
            },
        );
    // 원본 HFT `명조`의 굵은 음절도 32·24·13pt에서 1.05em씩 전진한다(문서 #630 1·28쪽
    // 한컴 2020 Print의 Type 3 원점, 보통 굵기 12pt는 1em).
    let myeongjo_syllable = latin.is_none()
        && ('가'..='힣').contains(&c)
        && !style.italic
        && style.source_font_is_hft
        && style
            .original_glyph_metric_family
            .as_deref()
            .is_some_and(|face| face == "명조");
    let font_tracking =
        if include_hft_bold_tracking && style.bold && !c.is_whitespace() && !c.is_control() {
            // #1185 저장 줄 확인용 사본에서만 옛 굵기 전진을 재생한다.
            // 공백과 영문은 각 글꼴의 원래 전진을 유지한다.
            if style.replay_hangul_bold && ('가'..='힣').contains(&c) {
                font_size * 0.05
            } else if otf_advance.is_some() {
                // 합성 굵기는 실제 글꼴 폭을 바꾸지 않는다. 원본에 독립적으로
                // 확인된 꾸밈 전진 계약이 있는 경우에만 추가 폭을 적용한다.
                if hanyang_gyeonmyeong_syllable
                    || hanyang_gyeonmyeong_ascii
                    || myeongjo_syllable
                    || otf_metrics.is_some_and(|font| font.needs_faux_bold(c))
                {
                    let verified_source = latin
                        .map_or(style.source_verified_hft_bold_tracking, |slot| {
                            slot.source_verified_hft_bold_tracking
                        });
                    let verified_program = verified_source
                        && otf_metrics.is_some_and(|font| font.has_verified_hft_bold_tracking(c));
                    // 선언 유형만 HFT인 실제 주 프로그램에는 fallback의 추정 꾸밈을
                    // 더하지 않는다. 원본 쿼리·프로그램 해시와 이 글리프의 실제 공급자가
                    // 모두 같아야 하며, 결측 글리프의 뒤 프로그램은 이 자격을 빌리지 않는다.
                    if style.source_hwp3_hft_bold
                        || source_hft_metric
                        || hanyang_gyeonmyeong_syllable
                        || hanyang_gyeonmyeong_ascii
                        || myeongjo_syllable
                        || verified_program
                        || declared_hangul_tracking
                        || (inferred_hft_fullwidth
                            && !latin
                                .map_or(style.selected_primary_font_program, |slot| {
                                    slot.selected_primary_font_program
                                })
                                .is_some_and(|digest| {
                                    otf_metrics
                                        .is_some_and(|font| font.glyph_program_matches(c, &digest))
                                }))
                    {
                        font_size * 0.05
                    } else {
                        let original_face = latin
                            .map_or(style.original_glyph_metric_family.as_deref(), |slot| {
                                slot.original_glyph_metric_family.as_deref()
                            });
                        crate::renderer::legacy_font_advances::bold_advance(
                            style,
                            c,
                            base_width_raw,
                            font_size,
                            original_face.map(String::as_str),
                        )
                    }
                } else {
                    0.0
                }
            } else if source_hft_metric
                || declared_hangul_tracking
                || hanyang_gyeonmyeong_syllable
                || hanyang_gyeonmyeong_ascii
                || myeongjo_syllable
                // HCI Poppy의 굵은 가운뎃점은 /Widths 384를 유지하고
                // 원본 HFT의 굵기 전진만 더한다(#1180 10·11·20쪽).
                || (c == '·'
                    && style.hangul2024_layout
                    && style.source_font_is_hft
                    && !style.source_hwp3_hft_bold
                    && !style.italic
                    && !style.natural_program_metrics
                    && !style.glyph_fallback_advance_explicit
                    && style.original_glyph_metric_family.as_deref().map(String::as_str)
                        == Some("HCI Poppy"))
                // 9/11/13pt 한컴 Print 굵기 대조의 음절 원점 전진을 유지한다.
                // 주 TrueType은 한글 음절 U+AC00..U+D7A3 전부를 직접 공급한다.
                || (latin.is_none()
                    && ('가'..='힣').contains(&c)
                    && (style.h2gtrm_faux_bold_tracking || (matches!(
                        style.metric_font_family.as_deref(),
                        Some("한양중고딕" | "한양중고딕 (HFT)")
                    )
                    && otf_metrics.is_some_and(|font| font.uses_h2gtrm_faux_bold()))))
                || (style.source_font_is_hft
                    && (width_source == "heuristicFullwidth"
                        // 넓은 기호 묶음의 한점 리더도 제 글리프라 굵기 전진을 함께 받는다.
                        || (c == '\u{2024}' && width_source == "measuredOriginalGlyph")))
            {
                font_size * 0.05
            } else {
                0.0
            }
        } else {
            0.0
        };
    // 한컴 2024 Print의 한양중고딕 굵게·장평 95%에서는 한글 단어 안의
    // 원점은 전각 격자를 따르고 굵기 전진은 단어 경계에서 한 번에 반영된다.
    // 다음 음절이 없을 때만 역순으로 세므로 같은 음절을 두 번 세지 않는다.
    // 한컴 2020 Print의 한양견명조 굵게·장평 95%(문서 #629 3쪽)도 같다: 7음절 단어 뒤의
    // 마침표는 음절 격자 끝보다 7×0.05em 오른쪽에서 시작한다.
    let font_tracking = if font_tracking > 0.0
        && ((style.hangul2024_layout
            && style.source_font_is_hft
            && style.metric_font_family.as_deref() == Some("한양중고딕 (HFT)"))
            || hanyang_gyeonmyeong_syllable)
        && ratio == 0.95
        && letter_spacing == 0.0
        && ('가'..='힣').contains(&c)
    {
        if chars
            .get(i + 1)
            .is_some_and(|next| ('가'..='힣').contains(next))
        {
            0.0
        } else {
            let count = chars[..i]
                .iter()
                .rev()
                .take_while(|ch| ('가'..='힣').contains(*ch))
                .count();
            font_tracking * (count + 1) as f64
        }
    } else {
        font_tracking
    };
    let extra_char_spacing = if i < style.unjustified_leading_spaces {
        0.0
    } else {
        style.extra_char_spacing
    };
    // 보충 메트릭은 백엔드가 실제로 그리는 전진폭이라 그 값을 그대로 쓴다(#7084).
    let glyph_advance_px = if supplemented {
        let advanced = (base_width_px + font_tracking) * ratio;
        advanced + glyph_letter_spacing(letter_spacing, advanced, font_size)
    } else {
        let em_fraction = match em_exact {
            Some(em) if !clamp_dash_leader => em,
            _ if font_size > 0.0 => base_width_px / font_size,
            _ => 0.0,
        };
        let spacing_fraction = if font_size > 0.0 {
            letter_spacing / font_size
        } else {
            0.0
        };
        // HFT 굵기의 추가 전진도 같은 장치 격자·장평·원본 자간을 소비한다.
        // glyph-fit walk는 include_hft_bold_tracking=false로 고유 폭을 유지한다.
        let tracking_em = if font_size > 0.0 {
            font_tracking / font_size
        } else {
            0.0
        };
        hancom_device_advance_px(
            em_fraction + tracking_em,
            font_size,
            ratio,
            spacing_fraction,
            matches!(c, ' ' | '\u{00A0}'),
        )
    };
    let mut final_width_px = glyph_advance_px + extra_char_spacing;
    let mut applied_letter_spacing_px = glyph_advance_px - base_width_px * ratio;
    let original_glyph_face = latin.map_or(style.original_glyph_metric_family.as_deref(), |slot| {
        slot.original_glyph_metric_family.as_deref()
    });
    let bold_tracking_px = crate::renderer::legacy_font_advances::bold_advance(
        style,
        c,
        base_width_px * ratio + applied_letter_spacing_px,
        font_size * ratio,
        original_glyph_face.map(String::as_str),
    );
    let bold_tracking_px =
        if include_hft_bold_tracking && font_tracking == 0.0 && otf_advance.is_none() {
            bold_tracking_px
        } else {
            0.0
        };
    final_width_px += bold_tracking_px;
    if c == ' ' && i >= style.unjustified_leading_spaces {
        final_width_px += style.extra_word_spacing;
    }
    if dash_leader {
        final_width_px += style.extra_dash_advance;
    }
    let mut without_bold_tracking_px = final_width_px - bold_tracking_px;
    let mut negative_spacing_clamped = false;
    if letter_spacing + extra_char_spacing < 0.0 {
        let min_width = base_width_px * ratio * 0.5;
        without_bold_tracking_px = without_bold_tracking_px.max(min_width);
        if final_width_px < min_width {
            applied_letter_spacing_px += min_width - final_width_px;
            final_width_px = min_width;
            negative_spacing_clamped = true;
        }
    }
    // 공백 최소값은 원 글자/자간의 측정 뒤에 소비하는 별도 공백 예산이다.
    // 글자 자간의 최소 전진 방어를 다시 걸어 공백을 되늘리지 않는다.
    if let Some(compression) = &style.space_compression {
        if c == ' ' || compression.every_glyph {
            let reduction = compression.reduction_at(i);
            final_width_px -= reduction;
            without_bold_tracking_px -= reduction;
            debug_assert!(final_width_px >= 0.0 || compression.every_glyph);
        }
    }
    CharWidthDecision {
        width_source,
        measurement_character: if width_source == "canonicalHangulMetric" {
            measurement_character
        } else {
            None
        },
        base_width_px,
        final_width_px,
        bold_tracking_px: final_width_px - without_bold_tracking_px,
        applied_letter_spacing_px,
        metric,
        character_match,
        dash_leader: clamp_dash_leader,
        negative_spacing_clamped,
    }
}

fn measure_char_width_embedded(
    font_family: &str,
    bold: bool,
    italic: bool,
    c: char,
    font_size: f64,
) -> Option<f64> {
    measure_char_width_embedded_decision(font_family, bold, italic, c, font_size).width_px
}

// ── 호환 래퍼 (기존 호출부 변경 없음) ──────────────────────────────

/// 텍스트 폭 추정
///
/// 기본 TextMeasurer(EmbeddedTextMeasurer, 내장 메트릭 + 휴리스틱)에 위임한다.
/// native/WASM 공통 — SVG byte 패리티의 전제다 (#4046).
pub(crate) fn estimate_text_width(text: &str, style: &TextStyle) -> f64 {
    default_measurer().estimate_text_width(text, style)
}

/// 텍스트 폭 — 본 구현 그대로, **마지막 반올림만 하지 않는다**.
///
/// [#7254] 줄 나눔(`renderer/composer/line_breaking.rs`)은 이미 반올림하지 않은 폭으로
/// 줄을 짜는데 배치는 `estimate_text_width` 의 정수 폭을 쓰고 있었다. 그러면 같은 줄을
/// 측정과 배치가 다른 폭으로 소비한다(`AGENTS.md` 의 "측정과 배치의 공통 결과"). run 이
/// 한 글자면 그 글자의 전진폭 자체가 반올림 대상이라 run 경계마다 최대 ±0.5px 가 붙고,
/// 뒤 run 들이 그만큼 밀린다. 정답지(한/글 PDF)도 소수 전진폭을 그대로 쓴다 —
/// `Haansoft Batang` 9.952pt(13.269px)에서 `【` 전진은 13.273 = 1.0003 em 이다.
///
/// `estimate_text_width_unrounded` 를 대신 쓰면 안 된다. 그쪽은 줄바꿈 엔진 전용의 다른
/// 구현이라 사용자 탭 스톱·인라인 탭 ext 데이터를 읽지 않아, 탭이 있는 줄에서 정렬 위치가
/// 통째로 사라진다.
pub(crate) fn estimate_text_width_exact(text: &str, style: &TextStyle) -> f64 {
    default_measurer().estimate_text_width_exact(text, style)
}

/// 텍스트 폭 추정 (round 없이 raw px 반환)
///
/// 줄바꿈 엔진 전용. 단일 문자 토큰의 반올림 누적 오차를 방지한다.
/// 한컴은 HWPUNIT 정수로 폭을 누적하므로, round 없이 px를 합산한 뒤
/// 줄바꿈 비교 시점에서 available_width와 비교하는 것이 더 정확하다.
pub(crate) fn estimate_text_width_unrounded(text: &str, style: &TextStyle) -> f64 {
    match estimate_text_width_unrounded_with_storage(text, style, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}
pub(crate) fn estimate_text_width_unrounded_with_storage<S: crate::storage::Storage>(
    text: &str,
    style: &TextStyle,
    storage: &S,
) -> Result<f64, S::Error> {
    measure_unrounded(text, style, AdvancePurpose::Layout, storage)
}

pub(crate) fn line_break_text_width(text: &str, style: &TextStyle) -> f64 {
    match measure_unrounded(
        text,
        style,
        AdvancePurpose::LineBreak,
        &crate::storage::Unbounded,
    ) {
        Ok(width) => width,
        Err(never) => match never {},
    }
}

fn measure_unrounded<S: crate::storage::Storage>(
    text: &str,
    style: &TextStyle,
    purpose: AdvancePurpose,
    storage: &S,
) -> Result<f64, S::Error> {
    let (_, _, tab_w) = style_params(style);
    let chars: Vec<char> = storage.collect(text.chars())?;
    let cluster_len = build_cluster_len_with_storage(&chars, storage)?;
    let char_count = chars.len();

    let supplemental = super::super::supplemental_metrics::standalone_scalar_mask_with_storage(
        text, style, storage,
    )?;
    let contextual = super::super::arabic_context::advances_with_storage(&chars, style, storage)?;
    let char_width = |i: usize| -> f64 {
        measure_scalar_advance(
            &chars,
            &cluster_len,
            i,
            style,
            supplemental.as_ref().is_some_and(|mask| mask[i]),
            purpose,
            contextual.as_ref().and_then(|widths| widths[i]),
        )
        .final_width_px
    };

    let mut total = 0.0;
    for i in 0..char_count {
        if cluster_len[i] == 0 {
            continue;
        }
        let c = chars[i];
        if c == '\t' {
            let abs_x = style.line_x_offset + total;
            if tab_w > 0.0 {
                let next_abs = ((abs_x / tab_w).floor() + 1.0) * tab_w;
                total = (next_abs - style.line_x_offset).max(total);
            }
            continue;
        }
        total += char_width(i);
    }
    Ok(total) // round 없이 반환
}

/// 한컴이 폭 변경 뒤 LINE_SEG를 다시 만들 때 쓰는 공백 advance.
///
/// 저장본은 글꼴 고유 공백 폭을 보존할 수 있지만, 한컴의 새 재조판은 반각 공백을
/// 사용한다(`use_font_space` 가 켜진 run 은 그 run 의 공백 기준폭, 아래 참조).
/// 이 규칙을 전역 측정에 넣으면 원본 저장 LINE_SEG의 정합이 깨지므로,
/// stale cell 복구나 LINE_SEG 부재 재조판처럼 새 줄을 만드는 경로만 opt-in한다.
///
/// 저장 metric과 재조판 metric이 같은 style에는 `None`을 반환해 별도 보정이 없도록
/// 한다. 따라서 글꼴명이나 고정 글자 크기에 의존하지 않는다.
pub(crate) fn hancom_regenerated_space_width(style: &TextStyle) -> Option<f64> {
    let (glyph_size, ratio, _) = style_params(style);
    let font_size = space_metric_font_size(style, glyph_size, true);
    // [#7387] `use_font_space` run 은 반각이 아니라 영문 슬롯 글꼴의 공백폭이 기준이다.
    // 이 값을 그대로 두면 아래 `stored_width` 비교가 늘 참이 되어, 고친 공백폭을
    // 다시 반각으로 되돌린다.
    let base_w = font_size * style.font_space_em.unwrap_or(0.5);
    let mut width = base_w * ratio
        + glyph_letter_spacing(style.letter_spacing, base_w * ratio, font_size)
        + style.extra_char_spacing
        + style.extra_word_spacing;
    if style.letter_spacing + style.extra_char_spacing < 0.0 {
        width = width.max(base_w * ratio * 0.5);
    }
    let stored_width = estimate_text_width_unrounded(" ", style);
    (width > stored_width + f64::EPSILON).then_some(width)
}

/// 글자별 X 위치 경계값 계산
///
/// N글자 → N+1개 경계값을 반환한다 (0번째는 0.0, N번째는 전체 폭).
/// run 내부 상대 좌표이며, 절대 좌표는 run.bbox.x + charX[i]로 계산한다.
pub(crate) fn compute_char_positions(text: &str, style: &TextStyle) -> Vec<f64> {
    let mut positions = default_measurer().compute_char_positions(text, style);
    if let Some(scale) = style.cell_advance_scale {
        for x in &mut positions {
            *x *= scale;
        }
    }
    positions
}

/// 실제 원점의 전진과 glyph 폭 맞춤을 구분할 HFT 굵기 간격의 존재 여부.
pub(crate) fn has_hft_bold_tracking(style: &TextStyle) -> bool {
    let own_metric =
        |face: Option<&str>| face.is_some_and(font_metrics_data::is_legacy_hft_metric_face);
    style.bold
        && (own_metric(style.metric_font_family.as_deref())
            || style
                .ascii_punct_latin
                .as_ref()
                .is_some_and(|latin| own_metric(latin.metric_font_family.as_deref())))
}

/// 같은 문자·탭 walk에서 HFT 굵기 전진만 제외한 glyph-fit 경계.
/// 원점은 굵기 간격을 포함한 layout positions를 계속 사용한다.
pub(crate) fn compute_glyph_fit_positions(text: &str, style: &TextStyle) -> Vec<f64> {
    default_measurer().compute_char_positions_with_hft_tracking(text, style, false)
}

/// 기존 문자 경계값과 exact-font pair positioning을 한 번만 계산하는 공통 진입점.
///
/// R4C의 line/token 소비자와 R4D의 backend replay가 같은 owned measurement를
/// 공유하기 위한 경계다. K0와 exact source 부재에서는 기존
/// [`compute_char_positions`] 결과를 그대로 보존한다.
pub(crate) fn compute_kerning_run_measurement(
    text: &str,
    style: &TextStyle,
    source_handle: Option<&ExactFontSourceHandle>,
    session: &mut KerningSourceSession<'_>,
) -> KerningRunMeasurement {
    let (effective_font_size_px, width_ratio, _) = style_params(style);
    let base_positions = compute_char_positions(text, style);
    super::super::kerning::compute_kerning_run_measurement(
        text,
        style.kerning,
        base_positions,
        effective_font_size_px,
        width_ratio,
        source_handle,
        session,
    )
}

/// 탭을 제외한 폭 결정은 최종 글자 위치 계산 없이 구할 수 있다.
/// 공백을 수집하지 않는 Canvas 메트릭 준비에서 불필요한 전체 run 측정을 없앤다.
pub(crate) fn char_width_decisions_without_advances<'a>(
    text: &str,
    style: &'a TextStyle,
) -> Vec<CharWidthDecision<'a>> {
    let chars: Vec<char> = text.chars().collect();
    let cluster_len = build_cluster_len(&chars);
    let supplemental = super::super::supplemental_metrics::standalone_scalar_mask(text, style);
    (0..chars.len())
        .map(|i| {
            char_width_decision(
                &chars,
                &cluster_len,
                i,
                style,
                supplemental.as_ref().is_some_and(|mask| mask[i]),
            )
        })
        .collect()
}

/// 실제 글자 위치 계산과 같은 경로로 폭 결정을 반환한다.
/// 탭은 문맥 의존 advance이므로 최종 위치 차이를 기록한다.
pub(crate) fn trace_char_width_decisions<'a>(
    text: &str,
    style: &'a TextStyle,
) -> Vec<CharWidthDecision<'a>> {
    let mut decisions = char_width_decisions_without_advances(text, style);
    if text.contains('\t') {
        let positions = compute_char_positions(text, style);
        for (i, ch) in text.chars().enumerate() {
            if ch != '\t' {
                continue;
            }
            let decision = &mut decisions[i];
            let advance = positions
                .get(i + 1)
                .zip(positions.get(i))
                .map(|(after, before)| after - before)
                .unwrap_or(0.0);
            decision.width_source = "tabAdvance";
            decision.base_width_px = advance;
            decision.final_width_px = advance;
            decision.bold_tracking_px = 0.0;
            decision.applied_letter_spacing_px = 0.0;
            decision.metric = None;
            decision.character_match = "notApplicable";
            decision.dash_leader = false;
            decision.negative_spacing_clamped = false;
        }
    }
    decisions
}

// ── 문자 분류 함수 ──────────────────────────────────────────────────

/// CJK 문자 여부 판별 (EmbeddedTextMeasurer의 히우리스틱 폭 계산에서 사용)
pub(crate) fn is_cjk_char(c: char) -> bool {
    c == '\u{3007}' // 한자 숫자 영: Unicode East_Asian_Width=W, 한컴 Print 전진 1em
    || ('\u{1100}'..='\u{11FF}').contains(&c) // 한글 자모
    || ('\u{3130}'..='\u{318F}').contains(&c) // 한글 호환 자모 (ㆍ U+318D 포함)
    || ('\u{AC00}'..='\u{D7AF}').contains(&c) // 한글 음절
    || ('\u{A960}'..='\u{A97F}').contains(&c) // 한글 자모 확장-A (옛한글 초성)
    || ('\u{D7B0}'..='\u{D7FF}').contains(&c) // 한글 자모 확장-B (옛한글 중/종성)
    || ('\u{4E00}'..='\u{9FFF}').contains(&c) // CJK Unified Ideographs
    || ('\u{3400}'..='\u{4DBF}').contains(&c) // CJK Extension A
    || ('\u{F900}'..='\u{FAFF}').contains(&c) // CJK Compatibility
    || ('\u{3040}'..='\u{30FF}').contains(&c) // 히라가나/카타카나
    || ('\u{FF00}'..='\u{FFEF}').contains(&c) // 전각 문자
}

/// 실제 글리프 폭이 반각(em/2)보다 뚜렷이 좁은 구두점·기호.
/// 메트릭 DB 미등록 폰트의 폴백 폭 계산 시 `font_size * 0.5` 대신
/// `font_size * 0.3` 을 쓰도록 분기하는 기준 (Task #257).
///
/// General Punctuation 좁은 글리프 확장: 휴먼명조 U+2027 등 DB 미수록
/// 폰트의 폴백 `font_size * 0.5` 가 한컴 대비 ~10px 과대 (font-size 20px
/// 기준). 한컴은 약 0.25-0.3 em 으로 렌더하므로 동일 분기 적용.
fn is_narrow_punctuation(c: char) -> bool {
    matches!(
        c,
        ',' | '.' | ':' | ';' | '\'' | '"' | '`' |
        '\u{00B7}' |  // · MIDDLE DOT
        '\u{2018}' |  // ' LEFT SINGLE QUOTATION MARK
        '\u{2019}' |  // ' RIGHT SINGLE QUOTATION MARK
        '\u{2027}' |  // ‧ HYPHENATION POINT
        // [Task #1735] 한글 방점. 렌더 경로에서 좁은 가운데 점(·)으로 치환되므로
        // 측정 폭도 narrow 로 맞춰 측정-렌더 폭 정합 유지(0.5em 기본 폴백 방지).
        '\u{302E}' |  // 〮 HANGUL SINGLE DOT TONE MARK (방점)
        '\u{302F}' // 〯 HANGUL DOUBLE DOT TONE MARK (쌍방점)
    )
}

/// [#2239] 괄호 '(' ')' narrow 폭(0.3em) — 사다리 실측 폰트 한정.
///
/// 통제 사다리 실측(#2195 stage30/31): 휴먼명조 '(' = 0.31em(embedded 정합),
/// 한양중고딕 '(' <= 317HU(0.29em) — fallback 0.5em 은 과대
/// (76076 표325 r0 '(정량)영향집단명' 11pt: 8800>8642 로 2줄, 한글 1줄).
/// 단 HY신명조·바탕 계열은 0.5em(#2156 ASCII 폭 표 정합)이므로 폰트 무관
/// `is_narrow_punctuation` 전역 분류는 금지 — 실측된 폰트에서만 좁힌다.
/// (KoPub 계열은 `kopub_char_width` 자체 분기에서 별도 실측 근거로 유지.)
fn is_narrow_paren_for_font(font_family: &str, c: char) -> bool {
    if !matches!(c, '(' | ')') {
        return false;
    }
    let primary = font_family.split(',').next().unwrap_or(font_family).trim();
    primary.contains("휴먼명조") || primary.contains("한양중고딕") || primary.contains("HY중고딕")
}

/// [#6023] Halfwidth and Fullwidth Forms 블록의 **반각** 구간.
///
/// FF00–FF60(전각 ASCII 변형)·FFE0–FFE6(전각 기호)은 전각이 맞지만,
/// FF61–FFDC(｡｢｣､･, 반각 가타카나, 반각 한글 자모)와 FFE8–FFEE(반각 기호)는
/// 유니코드 정의상 반각이다. 폴백 폭 분류에서 이 구간을 전각 블랭킷보다
/// 먼저 가른다.
fn is_unicode_halfwidth_form(c: char) -> bool {
    ('\u{FF61}'..='\u{FFDC}').contains(&c) || ('\u{FFE8}'..='\u{FFEE}').contains(&c)
}

/// 한컴이 수평 조판에서 반각 advance 로 처리하는 CJK 낫표.
///
/// 일부 등록 폰트는 `「」` glyph advance 를 전각으로 제공하지만, 한컴 PDF 기준
/// 본문 조판에서는 법령명 낫표 뒤에 전각 공백처럼 보이는 간격이 생기지 않는다
/// (#2020 돋움체 여권신청서).
///
/// 다만 휴먼명조·HY헤드라인M 에서는 한글이 전폭을 쓴다 (#6060). 메트릭 DB 의
/// 「 폭은 두 계열 모두 `em_size` 이므로 일괄 반각 오버레이가 아니라 글꼴별로
/// 갈라야 한다.
/// 한컴 2024 Print에서 함초롬바탕이 공급하는 글리프 후보.
/// 원래 글꼴과 슬롯은 hancom2024_resupplies_glyph에서 구분한다.
pub(crate) fn is_hancom2024_hcr_supplied_glyph(c: char) -> bool {
    matches!(
        c,
        '\u{2024}' | '\u{2027}' | '\u{300C}' | '\u{300D}' | '\u{3010}' | '\u{3011}' | '\u{278A}'
            ..='\u{2793}'
    )
}

/// 이 글자 모양의 `c` 를 한컴 2024 Print 가 함초롬바탕으로 공급하는가 — 측정과 저장 줄
/// 판정(`stored_rows_hold_resupplied_glyph`)이 같은 판정을 쓴다.
pub(crate) fn hancom2024_resupplies_glyph(style: &TextStyle, c: char) -> bool {
    if !is_hancom2024_hcr_supplied_glyph(c)
        || !style.hangul2024_layout
        || style.natural_program_metrics
        || style.italic
    {
        return false;
    }
    if matches!(c, '\u{278A}'..='\u{2793}') {
        // 한글 2024는 한양신명조 HFT 기호 슬롯의 음각 고딕 원문자를
        // 함초롬바탕으로 공급한다. 별도 글리프 공급자를 지정한 경우는 보존한다.
        return style.source_font_is_hft
            && !style.source_hwp3_hft_bold
            && !style.glyph_fallback_advance_explicit
            && style
                .original_glyph_metric_family
                .as_deref()
                .map(String::as_str)
                == Some("한양신명조");
    }
    if style.source_font_is_hft {
        return false;
    }
    let metric_family = style
        .metric_font_family
        .as_deref()
        .unwrap_or(&style.font_family);
    let face = css_primary_face(crate::renderer::legacy_font_advances::measurement_face(
        metric_family,
    ));
    // 한컴 윤고딕의 누락 기호는 함초롬바탕의 289/1000em 글리프다.
    // 한글 2024 인쇄본에서 230의 두 기호와 240의 가운뎃점을 확인했다.
    if c == '\u{2027}' || (c == '\u{2024}' && face == "한컴 윤고딕 230") {
        return !style.glyph_fallback_advance_explicit
            && matches!(face, "한컴 윤고딕 230" | "한컴 윤고딕 240");
    }
    // 굴림체의 cmap에는 한점 리더가 없다. 한글 2024는 이 글자만
    // 함초롬바탕으로 공급한다. 괄호·낫표의 고정폭 동작은 보존한다.
    face == "한컴바탕" || (c == '\u{2024}' && matches!(face, "굴림체" | "GulimChe"))
}

pub(crate) fn is_halfwidth_cjk_quote(c: char) -> bool {
    matches!(c, '\u{300C}' | '\u{300D}')
}

/// 페인트가 「」 글리프를 반각 공간에 눌러 그려야 하는지 — **측정과 같은 판정**이어야 한다.
///
/// 측정은 고정폭 메트릭(`is_monospace_metric`)이고 글리프 advance 가 `em_size` 이상일 때만
/// 반각 오버레이를 적용한다. 페인트가 폰트 **이름 목록**으로 따로 판정하면 두 경로가 갈린다.
///
/// - 이름 목록 밖 고정폭(바탕체·궁서체·D2Coding): advance 는 반각인데 글리프는 전각으로
///   그려져 다음 글자와 겹친다.
/// - 이름에 `돋움체` 를 포함하지만 메트릭 DB 밖(KoPub돋움체): advance 는 전각인데 글리프만
///   반각으로 눌려 오른쪽에 빈 공간이 남는다.
///
/// 그래서 판정을 이름이 아니라 측정 결정 하나로 통일한다. 돋움체 반각(#2020)과
/// 휴먼명조·HY헤드라인M 전폭(#6060)은 메트릭만으로 그대로 갈린다.
pub fn forces_halfwidth_cjk_quote(
    font_family: &str,
    bold: bool,
    italic: bool,
    c: char,
    font_size: f64,
) -> bool {
    if !is_halfwidth_cjk_quote(c) {
        return false;
    }
    measure_char_width_embedded_decision(font_family, bold, italic, c, font_size).width_source
        == HALFWIDTH_PUNCTUATION_WIDTH_SOURCE
}

/// 페인트가 `U+2018..=U+2027` 구두점을 반각 공간에 눌러 그려야 하는지.
///
/// 측정이 선택한 반각·협폭 보정만 paint에서도 적용한다.
/// 원 프로그램 폭이나 전각 폴백을 쓰는 기호를 별도로 좁히지 않는다.
pub fn forces_halfwidth_punct_paint(style: &TextStyle, c: char) -> bool {
    if !matches!(c, '\u{2018}'..='\u{2027}') {
        return false;
    }
    let metric_family = style
        .metric_font_family
        .as_deref()
        .unwrap_or(&style.font_family);
    let decision = measure_char_width_embedded_decision_for_font(
        metric_family,
        style.bold,
        style.italic,
        c,
        style.font_size,
        style.font_metric_trusted,
        style.hft_hangul_face,
        !style.source_font_is_hft,
    );
    // 측정이 실제로 좁힌 프로그램만 같은 paint 보정을 소비한다.
    // 전각 기호의 metric miss나 원 프로그램 폭은 문자 범위만으로 다시 누르지 않는다.
    matches!(
        decision.width_source,
        HALFWIDTH_PUNCTUATION_WIDTH_SOURCE | "metricNarrowPunctuationOverlay"
    )
}

/// 3 개 이상 연속하는 dash leader 시퀀스의 일부 여부 (Task #352).
///
/// 한컴 문서의 빈칸/구분선은 ASCII '-' 반복으로 구성되며, PDF 도 좁은
/// advance 로 렌더된다. 그러나 일부 한글 폰트(HY신명조 등) 의 메트릭 DB 가
/// '-' 글리프 폭을 0.83 em 으로 저장하고 있어 반복 시 자연 폭이
/// 사용 가능 폭을 크게 초과한다. 본 헬퍼로 leader 시퀀스를 식별해
/// 좁은 advance(`font_size * 0.3`) 로 재산출한다.
///
/// 자연 텍스트의 단발 dash(예: "stimulus-driven", "32.-") 는 ≥3 조건을
/// 만족하지 않으므로 영향 없음.
fn is_dash_leader_run(chars: &[char], i: usize) -> bool {
    if chars[i] != '-' {
        return false;
    }
    let mut count = 1usize;
    let mut j = i;
    while j > 0 && chars[j - 1] == '-' {
        count += 1;
        j -= 1;
        if count >= 3 {
            return true;
        }
    }
    let mut j = i;
    while j + 1 < chars.len() && chars[j + 1] == '-' {
        count += 1;
        j += 1;
        if count >= 3 {
            return true;
        }
    }
    false
}

/// 이체자 선택자(IVS, U+E0100–E01EF).
pub(crate) fn is_ideographic_variation_selector(c: char) -> bool {
    ('\u{E0100}'..='\u{E01EF}').contains(&c)
}

/// 이체자 선택자가 수정할 수 있는 기저 한자(CJK 통합 한자·확장·호환 한자).
fn is_ideographic_variation_base(c: char) -> bool {
    matches!(c,
        '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{20000}'..='\u{3FFFF}')
}

/// 기저 한자와 이체자 선택자 사이에서는 글자 모양과 줄을 나누지 않는다.
pub(crate) fn is_ideographic_variation_pair(chars: &[char], start: usize) -> bool {
    matches!(chars.get(start..), Some([base, selector, ..])
        if is_ideographic_variation_base(*base) && is_ideographic_variation_selector(*selector))
}

/// 앞 글자가 한자가 아닌(run 머리 포함) 이체자 선택자.
/// 정상 열은 글자 모양·언어 슬롯·줄 나눔에서 기저 한자를 따라 종전 측정을 유지한다.
pub(crate) fn is_orphan_ideographic_variation_selector(chars: &[char], i: usize) -> bool {
    is_ideographic_variation_selector(chars[i])
        && (i == 0 || !is_ideographic_variation_pair(chars, i - 1))
}

/// 한컴 Print 가 대체 글꼴의 glyph 0(Haansoft Batang `.notdef`, 1024/1024 전진)으로
/// 찍는 소유자 없는 문자. 고친 기저 한자가 없는 이체자 선택자와 보충 사용자 영역 B
/// (U+100000–10FFFD) 문자다. 보충 영역 B 는 rhwp 의 한컴 기호 대응·동봉 PUA·원 PUA
/// 프로그램 어느 것도 소유하지 않으며, 독립 한컴 2020 Print(2010 저장 보고서
/// 1430000-201200027, 44쪽 등 휴먼명조 run 의 U+100089 글머리)는 이를 내장 부분 글꼴의
/// CID 0 빈 네모로 1em 전진에 찍었다. 실제 글꼴 메트릭이 있으면 그 결과가 먼저 이긴다.
pub(crate) fn is_hancom_print_glyph_zero(chars: &[char], i: usize) -> bool {
    is_orphan_ideographic_variation_selector(chars, i)
        || ('\u{100000}'..='\u{10FFFD}').contains(&chars[i])
}

/// 한컴이 전각으로 처리하는 기호 (메트릭 폴백 시 font_size 사용)
fn is_fullwidth_symbol(c: char) -> bool {
    matches!(c,
        '\u{2103}' |                   // ℃: Hancom Print Type3 full-em advance; a missing metric is not a half-em glyph
        '\u{2113}' |                   // ℓ: Hancom Print Type3 full-em advance; glyph metric hits retain precedence
        '\u{20A9}' |                   // ₩ WON SIGN
        '\u{20AC}' |                   // € EURO SIGN
        '\u{00A3}' |                   // £ POUND SIGN
        '\u{00A5}'                     // ¥ YEN SIGN
        | '\u{F00E1}'                 // 한컴 사각 인(印): Print CID 전진폭 1000
        // 심결제도 연구보고서 42·43쪽 Print에서 원본 화살표와 동일한
        // Haansoft Batang 글리프는 1024/1024em이다. 메트릭 결측으로
        // 반각을 쓰면 85% 장평의 가운데 정렬에서 약 3.4px 오른쪽으로 밀린다.
        | '\u{F0034}' | '\u{F0036}'
        // 한컴 작은 고리점: 수원시 지방공무원 인사 규칙 71쪽 Print 의 휴먼명조 run 이 Haansoft Batang
        // 글리프(1024/1024em)를 1em 전진으로 찍는다.
        | '\u{F02ED}'
    )
    || ('\u{2190}'..='\u{21FF}').contains(&c) // Arrows (→, ⇨, ⇒ 등)
    || ('\u{2460}'..='\u{24FF}').contains(&c) // Enclosed Alphanumerics (①②③ 등)
    // Block Elements(█▌ 등): 한컴바탕·한컴돋움은 32자 모두 1024/1024em이다. 원 글꼴에 없어
    // 한컴바탕으로 찍힌 `▌`도 1em 전진한다(문서 이슈 #654 4쪽, 윤고딕120 제목).
    || ('\u{2580}'..='\u{259F}').contains(&c)
    || ('\u{25A0}'..='\u{25FF}').contains(&c) // Geometric Shapes (□■▲◆○ 등, 섹션 머리 기호)
    || ('\u{2600}'..='\u{26FF}').contains(&c) // Miscellaneous Symbols (☆★ 등)
    || ('\u{2700}'..='\u{27BF}').contains(&c) // Dingbats (✓✗ 등)
    || ('\u{3200}'..='\u{32FF}').contains(&c) // Enclosed CJK Letters (㉠㉡ 등)
    || ('\u{3300}'..='\u{33FF}').contains(&c) // CJK Compatibility (㎜㎝ 등)
    || ('\u{2160}'..='\u{217F}').contains(&c) // Roman Numerals (Ⅰ Ⅱ Ⅲ 등)
}

/// 텍스트를 렌더링 클러스터 단위로 분할한다.
/// 한글 자모 조합 시퀀스(초+중+종)를 하나의 클러스터로 묶어
/// 옛한글(아래아 등)이 올바르게 합성될 수 있도록 한다.
/// 반환값: Vec<(시작_문자_인덱스, 클러스터_문자열)>
pub fn split_into_clusters(text: &str) -> Vec<(usize, String)> {
    borrowed_clusters(text)
        .map(|(index, cluster)| (index, cluster.to_owned()))
        .collect()
}

pub(crate) fn borrowed_clusters(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut chars = text.char_indices().enumerate().peekable();
    std::iter::from_fn(move || {
        let (index, (start, first)) = chars.next()?;
        if is_hangul_choseong(first)
            && chars
                .next_if(|(_, (_, ch))| is_hangul_jungseong(*ch))
                .is_some()
        {
            chars.next_if(|(_, (_, ch))| is_hangul_jongseong(*ch));
        }
        let end = chars.peek().map_or(text.len(), |(_, (byte, _))| *byte);
        Some((index, &text[start..end]))
    })
}

/// 세로쓰기에서 CW 90° 회전해야 하는 문자 판별
///
/// text_direction과 무관하게 항상 회전되는 문자:
/// - 괄호류: ( ) [ ] { } < > 〈 〉 《 》 「 」 『 』 【 】
/// - 문장부호: . , _ - ~ … ― ─
pub(crate) fn is_vertical_rotate_char(c: char) -> bool {
    matches!(
        c,
        '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>'
        | '.' | ',' | '_' | '-' | '~'
        | '\u{2026}' // … (ellipsis)
        | '\u{2015}' // ― (horizontal bar)
        | '\u{2500}' // ─ (box drawing horizontal)
        | '\u{2014}' // — (em dash)
        | '\u{2013}' // – (en dash)
        | '\u{3008}' | '\u{3009}' // 〈 〉
        | '\u{300A}' | '\u{300B}' // 《 》
        | '\u{300C}' | '\u{300D}' // 「 」
        | '\u{300E}' | '\u{300F}' // 『 』
        | '\u{3010}' | '\u{3011}' // 【 】
        | '\u{FF08}' | '\u{FF09}' // （ ）
        | '\u{FF3B}' | '\u{FF3D}' // ［ ］
        | '\u{FF5B}' | '\u{FF5D}' // ｛ ｝
    )
}

/// 세로쓰기 기호 대체: 수평 형태 → 세로 형태 Unicode 변환
///
/// CJK Compatibility Forms (U+FE30-FE4F) 및 Vertical Forms 활용.
/// 대체 가능한 문자가 있으면 Some(세로형태)를 반환하고,
/// 없으면 None을 반환한다 (호출측에서 회전 처리).
pub(crate) fn vertical_substitute_char(c: char) -> Option<char> {
    match c {
        // 괄호류
        '(' | '\u{FF08}' => Some('\u{FE35}'), // ︵
        ')' | '\u{FF09}' => Some('\u{FE36}'), // ︶
        '{' | '\u{FF5B}' => Some('\u{FE37}'), // ︷
        '}' | '\u{FF5D}' => Some('\u{FE38}'), // ︸
        '[' | '\u{FF3B}' => Some('\u{FE39}'), // ︹
        ']' | '\u{FF3D}' => Some('\u{FE3A}'), // ︺
        '\u{3010}' => Some('\u{FE3B}'),       // 【 → ︻
        '\u{3011}' => Some('\u{FE3C}'),       // 】 → ︼
        '\u{3008}' => Some('\u{FE3F}'),       // 〈 → ︿
        '\u{3009}' => Some('\u{FE40}'),       // 〉 → ﹀
        '\u{300A}' => Some('\u{FE3D}'),       // 《 → ︽
        '\u{300B}' => Some('\u{FE3E}'),       // 》 → ︾
        '\u{300C}' => Some('\u{FE41}'),       // 「 → ﹁
        '\u{300D}' => Some('\u{FE42}'),       // 」 → ﹂
        '\u{300E}' => Some('\u{FE43}'),       // 『 → ﹃
        '\u{300F}' => Some('\u{FE44}'),       // 』 → ﹄
        // 대시/선
        '\u{2014}' => Some('\u{FE31}'), // — → ︱ (em dash)
        '\u{2013}' => Some('\u{FE32}'), // – → ︲ (en dash)
        '\u{2015}' => Some('\u{FE31}'), // ― → ︱ (horizontal bar)
        '\u{2500}' => Some('\u{2502}'), // ─ → │ (box drawing)
        // 말줄임
        '\u{2026}' => Some('\u{FE19}'), // … → ︙ (vertical ellipsis)
        // 물결표
        '~' => Some('\u{FE34}'), // ~ → ︴ (vertical wavy low line)
        // 밑줄
        '_' => Some('\u{FE33}'), // _ → ︳ (vertical low line)
        _ => None,
    }
}

pub(crate) fn estimate_text_width_with_storage<S: crate::storage::Storage>(
    text: &str,
    style: &TextStyle,
    storage: &S,
) -> Result<f64, S::Error> {
    Ok(default_measurer()
        .estimate_text_width_exact_with_storage(text, style, storage)?
        .round())
}

// ── 테스트 ──────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_4442_noto_sans_kr_regular_ascii_shared_width_uses_tracked_advances() {
        let style = TextStyle {
            font_family: "Noto Sans KR".to_string(),
            font_size: 1000.0,
            ..Default::default()
        };

        // 폰트 전진(1000em) 608·575·608·599·608·635 를 [#7702] 한/글 장치 격자
        // (ppem 18750, 단위 반올림)에 올린 단위 × 4/75 px.
        let mut expected = vec![0.0];
        for units in [11400.0, 10781.0, 11400.0, 11231.0, 11400.0, 11906.0] {
            expected.push(expected.last().unwrap() + units * 4.0 / 75.0);
        }
        assert_eq!(
            estimate_text_width_unrounded("AVATAR", &style),
            *expected.last().unwrap()
        );
        assert_eq!(compute_char_positions("AVATAR", &style), expected);
    }

    /// [진단] 흔한 폰트의 라틴 metric 커버리지 — 없으면 0.5em 폴백(캐럿·재래핑 부정확).
    /// `cargo test --lib latin_metric_coverage_report -- --nocapture` 로 표를 본다.
    #[test]
    fn latin_metric_coverage_report() {
        let fonts = [
            "바탕",
            "돋움",
            "굴림",
            "궁서",
            "맑은 고딕",
            "함초롬바탕",
            "함초롬돋움",
            "한컴바탕",
            "한컴돋움",
            "HY견고딕",
            "HY견명조",
            "HY중고딕",
            "HY신명조",
            "휴먼명조",
            "한양신명조",
            "중고딕",
            "Noto Sans KR",
            "Noto Serif KR",
            "Batang",
            "Dotum",
            "Gulim",
            "Arial",
            "Times New Roman",
            "Calibri",
            "KoPub바탕체",
            "KoPub돋움체",
            "나눔고딕",
            "나눔명조",
            "굴림체",
            "돋움체",
        ];
        let mut have = 0;
        for f in fonts {
            let ok = font_family_has_metrics(f, false, false);
            // 함초롬바탕/HCR 은 자동 생성 hmtx 표를 타므로
            // metric 유무와 무관하게 정확하다 — 표시해 둔다.
            // 함초롬(HCR)·KoPub 은 별도 per-glyph 경로가 있어 metric 유무와 무관하게 정확하다.
            let dedicated = f.contains("함초롬")
                || f.contains("HCR")
                || f.contains("KoPub")
                || measure_char_width_embedded(f, false, false, 'E', 100.0).is_some();
            let tag = if ok {
                "metric 있음"
            } else if dedicated {
                "전용 표(정확)"
            } else {
                "→ 0.5em 폴백"
            };
            println!("  {f:<22} {tag}");
            have += (ok || dedicated) as u32;
        }
        println!(
            "
  {}/{} 정확, 나머지는 라틴 0.5em 폴백",
            have,
            fonts.len()
        );
        // 회귀 가드 — 흔한 폰트 커버리지가 떨어지면 캐럿·재래핑이 부정확해진다(§4.29).
        assert!(have >= 29, "라틴 metric 커버리지 회귀: {have}/30");
    }

    /// 테스트용 고정 폭 텍스트 측정기
    ///
    /// 모든 문자를 동일한 폭으로 측정한다.
    /// 결정론적 테스트와 레이아웃 로직 검증에 사용한다.
    pub struct MockTextMeasurer {
        pub char_width: f64,
    }

    impl TextMeasurer for MockTextMeasurer {
        fn estimate_text_width(&self, text: &str, style: &TextStyle) -> f64 {
            let (font_size, ratio, tab_w) = style_params(style);
            let chars: Vec<char> = text.chars().collect();
            let cluster_len = build_cluster_len(&chars);
            let mut total = 0.0;
            for i in 0..chars.len() {
                if cluster_len[i] == 0 {
                    continue;
                }
                if chars[i] == '\t' {
                    total = ((total / tab_w).floor() + 1.0) * tab_w;
                    continue;
                }
                total += self.char_width * ratio + style.letter_spacing;
                if i >= style.unjustified_leading_spaces {
                    total += style.extra_char_spacing;
                }
                if chars[i] == ' ' && i >= style.unjustified_leading_spaces {
                    total += style.extra_word_spacing;
                }
            }
            total
        }

        fn compute_char_positions(&self, text: &str, style: &TextStyle) -> Vec<f64> {
            let (font_size, ratio, tab_w) = style_params(style);
            let chars: Vec<char> = text.chars().collect();
            let cluster_len = build_cluster_len(&chars);
            let mut positions = Vec::with_capacity(chars.len() + 1);
            let mut x = 0.0;
            positions.push(x);
            for i in 0..chars.len() {
                if cluster_len[i] == 0 {
                    positions.push(x);
                    continue;
                }
                if chars[i] == '\t' {
                    x = ((x / tab_w).floor() + 1.0) * tab_w;
                    positions.push(x);
                    continue;
                }
                x += self.char_width * ratio + style.letter_spacing;
                if i >= style.unjustified_leading_spaces {
                    x += style.extra_char_spacing;
                }
                if chars[i] == ' ' && i >= style.unjustified_leading_spaces {
                    x += style.extra_word_spacing;
                }
                positions.push(x);
            }
            positions
        }
    }

    // ── #4701 함초롬바탕 라틴 = 폰트 hmtx ──

    /// 함초롬바탕(HCR Batang)의 비한글 문자는 **폰트 자신의 hmtx** 로 잰다.
    ///
    /// #2156 이 넣고 §4.31(`69bb0813d`)이 값을 갈아끼운 `HAANSOFT_BATANG_ASCII`
    /// 오버라이드를 제거한 자리다. 그 표는 한글 PDF 의 `가`↔ASCII origin 델타를
    /// **한국어 전각으로 정규화**해 만들었는데, 이 폰트의 한글 advance 가 0.970em
    /// 이라 전 ASCII 가 `1/0.970 = 1.0309` 배 부풀었다. `HANBatang.ttf` hmtx 대비
    /// 평균 +3.54% 였고, 표에 0.970 을 되곱하면 +1.11% 로 줄어 나머지가 origin
    /// 델타 방식의 추출 잡음임이 드러났다(#4701).
    ///
    /// 잡음의 증거: 이 폰트가 같은 advance(0.5500)를 주는 숫자 0~9 에 옛 표는
    /// 0.5651 과 0.5774 두 값을 배정했다. 폰트 메트릭이라면 있을 수 없는 차이다.
    ///
    /// 눈에 띄는 증상은 목차 점선 리더였다 — `·`(U+00B7)가 0.3330 으로 +4.1%
    /// 넓어 줄당 85개가 누적되면 줄 끝에서 약 21px 벌어졌다.
    ///
    /// 자동 생성 표(`font_metrics_data`)는 TTF 에서 추출한 것이라 hmtx 와 불일치가
    /// 0 이다. 그래서 고칠 것은 표가 아니라 그것을 가로채던 오버라이드였다.
    #[test]
    fn issue_4701_hcr_batang_latin_uses_font_hmtx() {
        let fs = 40.0 / 3.0; // 10pt = 13.333px
        let w = |c: char| {
            measure_char_width_embedded("함초롬바탕", false, false, c, fs)
                .unwrap_or_else(|| panic!("측정 실패: {c:?}"))
        };
        let hcr_batang = |c: char| {
            measure_char_width_embedded("HCR Batang", false, false, c, fs)
                .unwrap_or_else(|| panic!("HCR Batang 측정 실패: {c:?}"))
        };
        // HANBatang.ttf hmtx 실측 (upm=1000). 브라우저 measureText 실측과도 일치한다.
        for (c, em) in [
            ('(', 0.3200),
            (',', 0.3200),
            ('.', 0.3200),
            ('·', 0.3200),
            ('0', 0.5500),
            ('9', 0.5500),
            ('A', 0.7060),
        ] {
            assert!(
                (w(c) - fs * em).abs() < 0.05,
                "{c:?} {} ≠ {em}em (hmtx)",
                w(c)
            );
        }
        // 폰트가 같은 폭을 주는 글자에는 같은 값이 나와야 한다 — 옛 표의 잡음 재발 가드.
        for pair in [('0', '9'), ('(', ')'), ('.', ',')] {
            assert_eq!(w(pair.0), w(pair.1), "{pair:?} 는 hmtx 가 동일하다");
        }
        assert_eq!(w('('), hcr_batang('('), "별칭도 같은 경로를 타야 함");
        // 한글 음절·공백은 기존 경로(HCR hmtx / useFontSpace=0 em/2) 유지.
        assert!(
            (w('가') - fs * 0.9700).abs() < 0.05,
            "한글 {} ≠ 0.97em",
            w('가')
        );
    }

    // ── #2279 한컴돋움/한컴바탕 = Haansoft 실메트릭 ──

    /// 한컴돋움/한컴바탕의 실체는 Haansoft Dotum/Batang (HDOTUM.TTF/HBATANG.TTF
    /// name table 한국어명). 한글 PDF 실측(36398599 pi35 단일줄 무신축 '*' run:
    /// 0.583em, 한글 음절 1.0em)과 hmtx 가 일치 — HCR(함초롬) 메트릭('*' 0.498,
    /// 음절 0.97em)으로 회귀하면 '*' 마스킹 구분선·본문 래핑 줄수가 한글 대비
    /// ±1 이탈한다 (92 컨트롤셋 36398599/36399105 −1쪽 계열).
    #[test]
    fn issue_2279_hancom_dotum_batang_use_haansoft_metrics() {
        let fs = 20.0; // 15pt
        let w = |fam: &str, c: char| {
            measure_char_width_embedded(fam, false, false, c, fs)
                .unwrap_or_else(|| panic!("측정 실패: {fam} {c:?}"))
        };
        // 한컴돋움 = Haansoft Dotum
        assert!(
            (w("한컴돋움", '*') - fs * 0.583).abs() < 0.05,
            "'*' {}",
            w("한컴돋움", '*')
        );
        assert!(
            (w("한컴돋움", '0') - fs * 0.583).abs() < 0.05,
            "'0' {}",
            w("한컴돋움", '0')
        );
        assert!(
            (w("한컴돋움", '가') - fs * 1.0).abs() < 0.05,
            "'가' {}",
            w("한컴돋움", '가')
        );
        // 한컴바탕 = Haansoft Batang (음절 1.0em; ASCII 는 #2156 표와 동일)
        assert!(
            (w("한컴바탕", '가') - fs * 1.0).abs() < 0.05,
            "'가' {}",
            w("한컴바탕", '가')
        );
        assert!(
            (w("한컴바탕", '*') - fs * 0.5).abs() < 0.05,
            "'*' {}",
            w("한컴바탕", '*')
        );
        // 함초롬돋움은 종전대로 HCR Dotum 메트릭 유지 (한글 대체 여부 미실측)
        assert!(
            (w("함초롬돋움", '가') - fs * 0.97).abs() < 0.05,
            "HCR '가' {}",
            w("함초롬돋움", '가')
        );
        // ㆍ(U+318D): 한컴 계열은 area_dot 폴백 대신 embedded 메트릭(1.0em) 신뢰
        assert!(area_dot_fallback_width("한컴돋움", fs).is_none());
        assert!(area_dot_fallback_width("한컴바탕", fs).is_none());
        // [#7080] 폴백이 도는 글꼴은 **전각**이다. 메트릭이 없는 글꼴(사용자 슬롯 `명조`)
        // 에도 답은 전각이고, 그 경로가 갈려 있다는 것 자체가 계약이다.
        assert_eq!(area_dot_fallback_width("명조", fs), Some(fs));
        assert_eq!(area_dot_fallback_width("맑은 고딕", fs), Some(fs));
        assert_eq!(area_dot_fallback_width("한양신명조", fs), Some(fs));
    }

    // ── #2430 한양·휴먼 HFT 실측 메트릭의 native/WASM 정합 보장 ──

    /// 한양 4종·휴먼명조의 ASCII 전 구간(0x20..=0x7E)이 embedded 메트릭으로
    /// 해소됨을 고정한다. WASM 도 native 와 같은 EmbeddedTextMeasurer 를
    /// 쓰므로(#4046 통일), 이 커버리지가 성립하는 한 원본 글꼴이 없는
    /// Studio 환경(HY 대체 글리프 표시)에서도 줄바꿈·캐럿·선택 좌표를
    /// 결정하는 문자폭은 native 와 동일하다 — hybrid(HFT 실측 메트릭 +
    /// HY 대체 표시) 정책의 레이아웃 정합 근거.
    /// 회귀 시(원명 미해소 → 휴리스틱 폴백) embedded 커버리지 구멍이
    /// 셀 재래핑 줄수를 바꾼다 (#2430 재래핑 오발동의 재발 형태).
    #[test]
    fn issue_2430_legacy_faces_ascii_embedded_coverage() {
        let fs = 40.0 / 3.0; // 10pt = 13.333px
        for fam in [
            "한양신명조",
            "한양중고딕",
            "한양견명조",
            "한양견고딕",
            "휴먼명조",
        ] {
            for code in 0x20..=0x7Eu32 {
                let c = char::from_u32(code).unwrap();
                let w =
                    measure_char_width_embedded(fam, false, false, c, fs).unwrap_or_else(|| {
                        panic!("{fam} {c:?}: embedded 메트릭 미해소 — Canvas 폴백 회귀")
                    });
                assert!(w > 0.0, "{fam} {c:?}: 비정상 폭 {w}");
            }
        }
        // 실측 스팟 체크 (tools/task2430/measured/ ladder 실측 = 커밋 테이블):
        // 명조·중고딕 계열 숫자 0.497em, 견 계열 0.565em.
        let w = |fam: &str, c: char| measure_char_width_embedded(fam, false, false, c, fs).unwrap();
        assert!(
            (w("한양신명조", '0') - fs * 0.497).abs() < 0.05,
            "신명조 '0' {}",
            w("한양신명조", '0')
        );
        assert!(
            (w("휴먼명조", '0') - fs * 0.497).abs() < 0.05,
            "휴먼명조 '0' {}",
            w("휴먼명조", '0')
        );
        assert!(
            (w("한양견명조", '0') - fs * 0.565).abs() < 0.05,
            "견명조 '0' {}",
            w("한양견명조", '0')
        );
        assert!(
            (w("한양견고딕", '0') - fs * 0.565).abs() < 0.05,
            "견고딕 '0' {}",
            w("한양견고딕", '0')
        );
    }

    /// 한양중고딕 자연 공백은 양쪽 정렬의 늘림과 별개인 반각이다.
    /// 실제 TTF hmtx 생성 테이블을 변경하지 않아 HY중고딕과 다른 Hanyang face의
    /// 일반 반각 space 계약은 그대로다.
    #[test]
    fn issue_3820_hanyang_junggothic_space_uses_pdf_advance_only() {
        let fs = 40.0 / 3.0; // 10포인트 글꼴
        let hanyang = measure_char_width_embedded("한양중고딕", false, false, ' ', fs)
            .expect("한양중고딕 space metric");
        let hy = measure_char_width_embedded("HY중고딕", false, false, ' ', fs)
            .expect("HY중고딕 space metric");
        let other = measure_char_width_embedded("한양견고딕", false, false, ' ', fs)
            .expect("한양견고딕 space metric");

        assert!(
            (hanyang - quantize_hwp_px(fs * 0.5)).abs() < f64::EPSILON,
            "한양중고딕 PDF space advance={hanyang:.3}"
        );
        // 독립 PDF의 Type3 /Widths는 숫자 0~9를 모두 500/1000em으로 선언한다.
        for digit in '0'..='9' {
            let width = measure_char_width_embedded("한양중고딕", false, false, digit, fs)
                .expect("한양중고딕 숫자 메트릭");
            assert!(
                (width - quantize_hwp_px(fs * 0.5)).abs() < f64::EPSILON,
                "한양중고딕 숫자 {digit}는 PDF의 반각 전진폭을 보존해야 함: {width}"
            );
        }
        assert!(
            (hy - quantize_hwp_px(fs * 0.5)).abs() < f64::EPSILON,
            "HY중고딕 일반 반각 space={hy:.3}"
        );
        assert!(
            (other - quantize_hwp_px(fs * 0.5)).abs() < f64::EPSILON,
            "다른 한양 face 일반 반각 space={other:.3}"
        );
    }

    /// [#7418] 한양신명조 공백은 글자 크기와 무관하게 반각이다.
    ///
    /// 종전(#3820)에는 12pt 이상만 411/1024em 으로 좁혔다. 그 값은 `76076` p81 의
    /// condense 25 문단에서 **줄인** 공백이었고, 같은 기준 PDF 의 늘림·줄임 없는 줄은
    /// 13pt·14pt 모두 0.5em 이다. 줄임은 줄 나눔의 condense 규칙이 맡는다.
    #[test]
    fn issue_7418_hanyang_shinmyeongjo_space_is_half_em_at_every_size() {
        let standard_body_fs = 16.0; // 12pt
        let p81_fs = 56.0 / 3.0; // 14pt = 18.666px
        let receipt_fs = 40.0 / 3.0; // 10pt = 13.333px
        for (label, fs) in [
            ("12pt", standard_body_fs),
            ("14pt", p81_fs),
            ("10pt", receipt_fs),
        ] {
            let space = measure_char_width_embedded("한양신명조", false, false, ' ', fs)
                .expect("한양신명조 space metric");
            assert!(
                (space - quantize_hwp_px(fs * 0.5)).abs() < f64::EPSILON,
                "한양신명조 {label} 반각 space={space:.3}"
            );
        }

        let stale_split_style = TextStyle {
            font_family: "한양신명조".to_string(),
            font_size: standard_body_fs,
            ..Default::default()
        };
        // #4138 split stale-cell 재조판은 반각 공백을 쓴다. 측정 공백이 이미 반각이므로
        // 따로 넓힐 것이 없다.
        assert_eq!(
            hancom_regenerated_space_width(&stale_split_style),
            None,
            "#4138 split stale-cell 12pt space는 이미 반각이다"
        );
    }

    // ── MockTextMeasurer 테스트 ──

    #[test]
    fn test_mock_measurer_fixed_width() {
        let m = MockTextMeasurer { char_width: 10.0 };
        let style = TextStyle {
            font_size: 16.0,
            ..Default::default()
        };
        let w = m.estimate_text_width("ABC", &style);
        assert!((w - 30.0).abs() < 0.01, "expected 30.0, got {}", w);
    }

    #[test]
    fn test_mock_measurer_positions() {
        let m = MockTextMeasurer { char_width: 10.0 };
        let style = TextStyle {
            font_size: 16.0,
            ..Default::default()
        };
        let pos = m.compute_char_positions("AB", &style);
        assert_eq!(pos.len(), 3);
        assert!((pos[0]).abs() < 0.01);
        assert!((pos[1] - 10.0).abs() < 0.01);
        assert!((pos[2] - 20.0).abs() < 0.01);
    }

    #[test]
    fn test_mock_measurer_ratio() {
        let m = MockTextMeasurer { char_width: 10.0 };
        let style = TextStyle {
            font_size: 16.0,
            ratio: 0.5,
            ..Default::default()
        };
        let w = m.estimate_text_width("AB", &style);
        assert!(
            (w - 10.0).abs() < 0.01,
            "expected 10.0 (2*10*0.5), got {}",
            w
        );
    }

    #[test]
    fn test_mock_measurer_letter_spacing() {
        let m = MockTextMeasurer { char_width: 10.0 };
        let style = TextStyle {
            font_size: 16.0,
            letter_spacing: 2.0,
            ..Default::default()
        };
        let w = m.estimate_text_width("AB", &style);
        assert!(
            (w - 24.0).abs() < 0.01,
            "expected 24.0 (2*(10+2)), got {}",
            w
        );
    }

    #[test]
    fn test_mock_measurer_extra_word_spacing() {
        let m = MockTextMeasurer { char_width: 10.0 };
        let style = TextStyle {
            font_size: 16.0,
            extra_word_spacing: 5.0,
            ..Default::default()
        };
        // "A B" = A(10) + space(10+5) + B(10) = 35
        let w = m.estimate_text_width("A B", &style);
        assert!((w - 35.0).abs() < 0.01, "expected 35.0, got {}", w);
    }

    #[test]
    fn test_unicode_arrow_uses_symbol_advance() {
        let style = TextStyle {
            font_family: "KoPub돋움체 Light".to_string(),
            font_size: 10.0,
            ..Default::default()
        };

        let arrow = estimate_text_width("⇒", &style);
        let ascii = estimate_text_width("A", &style);
        assert!(
            arrow > ascii,
            "arrow should use symbol advance, arrow={arrow}, ascii={ascii}"
        );
    }

    #[test]
    fn test_mock_measurer_tab() {
        let m = MockTextMeasurer { char_width: 10.0 };
        let style = TextStyle {
            font_size: 16.0,
            ..Default::default()
        };
        // tab_w = font_size * 4 = 64, "\tA" → tab snaps to 64, then A at 74
        let pos = m.compute_char_positions("\tA", &style);
        assert_eq!(pos.len(), 3);
        assert!(
            (pos[1] - 64.0).abs() < 0.01,
            "tab should snap to 64, got {}",
            pos[1]
        );
        assert!(
            (pos[2] - 74.0).abs() < 0.01,
            "A should be at 74, got {}",
            pos[2]
        );
    }

    // ── EmbeddedTextMeasurer 테스트 ──

    #[test]
    fn test_embedded_measurer_latin_heuristic() {
        let m = EmbeddedTextMeasurer;
        let style = TextStyle {
            font_size: 16.0,
            ..Default::default()
        };
        // 기본 폰트("")는 내장 메트릭 없음 → 휴리스틱: Latin = font_size * 0.5
        let w = m.estimate_text_width("AB", &style);
        assert!(
            (w - 16.0).abs() < 0.01,
            "expected 16.0 (2*8.0 heuristic), got {}",
            w
        );
    }

    #[test]
    fn test_embedded_measurer_cjk_heuristic() {
        let m = EmbeddedTextMeasurer;
        let style = TextStyle {
            font_size: 16.0,
            ..Default::default()
        };
        // 기본 폰트("")는 내장 메트릭 없음 → 휴리스틱: CJK = font_size
        let w = m.estimate_text_width("가나", &style);
        assert!(
            (w - 32.0).abs() < 0.01,
            "expected 32.0 (2*16.0 heuristic), got {}",
            w
        );
    }

    #[test]
    fn test_kopub_dotum_hangul_872_advance() {
        let m = EmbeddedTextMeasurer;
        let style = TextStyle {
            font_family: "KoPub돋움체 Light".to_string(),
            font_size: 14.0,
            ..Default::default()
        };

        // [#6389] KoPub돋움체 한글 전각 872/1000em — 편람 kopub 오라클 PDF 임베드
        // 서브셋 CIDFont /W 직독(전 웨이트 1,203 글리프 만장일치 872). 종전 1.0
        // 은 KoPub 미설치 환경의 바탕 치환 렌더(86712)를 face 상수로 오인한 값.
        // 14px × 0.872 = 12.208 → HWPUNIT 양자화 12.2/자, 두 글자 24.4 를
        // estimate_text_width 가 총폭 round 해 24.0 (줄바꿈 비교는 unrounded).
        let w = m.estimate_text_width("가나", &style);
        assert_eq!(w, 24.0);
    }

    #[test]
    fn test_embedded_measurer_known_font() {
        let m = EmbeddedTextMeasurer;
        let style = TextStyle {
            font_family: "함초롬돋움".to_string(),
            font_size: 16.0,
            ..Default::default()
        };
        // 내장 메트릭이 있는 폰트: Latin 문자는 CJK보다 좁아야 함
        let w = m.estimate_text_width("A", &style);
        assert!(
            w > 0.0 && w < 16.0,
            "Latin 'A' should be narrower than CJK, got {}",
            w
        );
    }

    #[test]
    fn test_embedded_matches_free_fn() {
        // 자유 함수 래퍼가 EmbeddedTextMeasurer로 위임하는지 확인
        let style = TextStyle {
            font_size: 16.0,
            ..Default::default()
        };
        let free_fn_result = estimate_text_width("ABC가나다", &style);
        let trait_result = EmbeddedTextMeasurer.estimate_text_width("ABC가나다", &style);
        assert!(
            (free_fn_result - trait_result).abs() < 0.01,
            "free fn ({}) != trait ({})",
            free_fn_result,
            trait_result,
        );
    }

    #[test]
    fn test_embedded_positions_match_free_fn() {
        let style = TextStyle {
            font_size: 16.0,
            ..Default::default()
        };
        let free_fn_result = compute_char_positions("ABC", &style);
        let trait_result = EmbeddedTextMeasurer.compute_char_positions("ABC", &style);
        assert_eq!(free_fn_result.len(), trait_result.len());
        for (a, b) in free_fn_result.iter().zip(trait_result.iter()) {
            assert!((a - b).abs() < 0.01, "position mismatch: {} != {}", a, b);
        }
    }

    #[test]
    fn test_inline_object_placeholder_has_zero_advance() {
        let style = TextStyle {
            font_family: "Haansoft Dotum".to_string(),
            font_size: 12.0,
            ..Default::default()
        };

        assert_eq!(estimate_text_width("\u{FFFC}", &style), 0.0);
        assert_eq!(
            estimate_text_width("\u{FFFC}\u{FFFC}A", &style),
            estimate_text_width("A", &style),
            "U+FFFC placeholder 는 실제 TAC 노드가 따로 폭을 차지하므로 텍스트 폭에 더하면 안 됨"
        );

        let positions = compute_char_positions("\u{FFFC}A", &style);
        assert_eq!(positions[0], positions[1]);
        assert!(positions[2] > positions[1]);
    }

    // ── 오버플로우 압축 회귀 테스트 (Task #229) ──

    /// 음수 extra_char_spacing (오버플로우 압축)에서 narrow glyph(콤마)가
    /// 뒷 글자에 역진 겹침되지 않아야 한다. compute_char_positions 결과는
    /// 단조 비감소여야 한다.
    #[test]
    fn test_overflow_compression_positions_monotonic_comma() {
        let m = EmbeddedTextMeasurer;
        // 실제 재현 케이스: "65,063,026,600" 을 12pt 맑은 고딕으로,
        // extra_char_spacing = -2.88 (셀 오버플로우 압축 시나리오).
        let style = TextStyle {
            font_family: "맑은 고딕".to_string(),
            font_size: 12.0,
            ratio: 1.0,
            extra_char_spacing: -2.88,
            ..Default::default()
        };
        let positions = m.compute_char_positions("65,063,026,600", &style);
        for win in positions.windows(2) {
            assert!(
                win[1] >= win[0] - 1e-6,
                "positions must be non-decreasing: {:?}",
                positions
            );
        }
    }

    /// 실제 문서 재현 케이스: 압축은 CharShape 의 `letter_spacing` 을 통해 오며
    /// `extra_char_spacing` 은 0 일 수 있다. 가드 조건은 둘의 합이어야 한다.
    #[test]
    fn test_charshape_negative_letter_spacing_no_reverse() {
        let m = EmbeddedTextMeasurer;
        let style = TextStyle {
            font_family: "맑은 고딕".to_string(),
            font_size: 12.0,
            ratio: 1.0,
            letter_spacing: -2.88,
            extra_char_spacing: 0.0,
            ..Default::default()
        };
        let positions = m.compute_char_positions("65,063,026,600", &style);
        for win in positions.windows(2) {
            assert!(
                win[1] >= win[0] - 1e-6,
                "positions must be non-decreasing: {:?}",
                positions
            );
        }
    }

    /// 동일 시나리오에서 ASCII 마침표도 역진되지 않아야 한다.
    #[test]
    fn test_overflow_compression_positions_monotonic_period() {
        let m = EmbeddedTextMeasurer;
        let style = TextStyle {
            font_family: "맑은 고딕".to_string(),
            font_size: 12.0,
            ratio: 1.0,
            extra_char_spacing: -2.88,
            ..Default::default()
        };
        let positions = m.compute_char_positions("526.278", &style);
        for win in positions.windows(2) {
            assert!(
                win[1] >= win[0] - 1e-6,
                "positions must be non-decreasing: {:?}",
                positions
            );
        }
    }

    /// extra_char_spacing == 0 (비-압축) 경로는 클램프의 영향을 받지 않아야 한다.
    /// 21a02ec 이후의 동작과 동일해야 함.
    #[test]
    fn test_non_compression_width_unchanged_by_fix() {
        let m = EmbeddedTextMeasurer;
        let style_a = TextStyle {
            font_family: "맑은 고딕".to_string(),
            font_size: 12.0,
            ratio: 1.0,
            ..Default::default()
        };
        let w = m.estimate_text_width("65,063,026,600", &style_a);
        assert!(
            w > 50.0 && w < 200.0,
            "sanity: non-compression width reasonable, got {}",
            w
        );
    }

    // ── build_cluster_len 테스트 ──

    #[test]
    fn test_build_cluster_len_basic() {
        let chars: Vec<char> = "ABC".chars().collect();
        let cl = build_cluster_len(&chars);
        assert_eq!(cl, vec![1, 1, 1]);
    }

    #[test]
    fn test_build_cluster_len_hangul_jamo() {
        // 초성(ㄱ U+1100) + 중성(ㅏ U+1161) + 종성(ㄴ U+11AB) = 3자 1클러스터
        let chars: Vec<char> = "\u{1100}\u{1161}\u{11AB}".chars().collect();
        let cl = build_cluster_len(&chars);
        assert_eq!(cl, vec![3, 0, 0]);
    }

    #[test]
    fn test_build_cluster_len_mixed() {
        // "A" + 초성+중성 + "B"
        let chars: Vec<char> = "A\u{1100}\u{1161}B".chars().collect();
        let cl = build_cluster_len(&chars);
        assert_eq!(cl, vec![1, 2, 0, 1]);
    }

    // ── narrow glyph advance 회귀 (Task #257) ──
    //
    // `is_narrow_punctuation` 폴백 분기 검증. 메트릭 DB 및 `resolve_metric_alias`
    // 양쪽 모두에 등록되지 않은 이름을 사용해야 폴백 경로가 실제로 실행된다.
    // (과거엔 "HY헤드라인M" 을 사용했으나 Task #259 에서 alias 등록되며 폴백이
    // 우회됨 → 임의의 미등록 이름으로 교체.)
    const UNREGISTERED_FONT: &str = "__rhwp_test_unregistered_font__";

    #[test]
    fn test_narrow_glyph_comma_base_width() {
        let m = EmbeddedTextMeasurer;
        let style = TextStyle {
            font_family: UNREGISTERED_FONT.to_string(),
            font_size: 13.333,
            ratio: 1.0,
            ..Default::default()
        };
        // positions of "A,B": A at 0, , at A-advance, B at A-advance + ,-advance
        let positions = m.compute_char_positions("A,B", &style);
        let comma_advance = positions[2] - positions[1];
        assert!(
            comma_advance <= style.font_size * 0.35,
            "narrow comma advance should be ≤ font_size * 0.35 ({:.2}), got {:.2}",
            style.font_size * 0.35,
            comma_advance
        );
    }

    #[test]
    fn test_narrow_glyph_middle_dot_base_width() {
        let m = EmbeddedTextMeasurer;
        let style = TextStyle {
            font_family: UNREGISTERED_FONT.to_string(),
            font_size: 16.667,
            ratio: 1.0,
            ..Default::default()
        };
        let positions = m.compute_char_positions("가\u{00B7}나", &style);
        let dot_advance = positions[2] - positions[1];
        assert!(
            dot_advance <= style.font_size * 0.35,
            "narrow middle-dot advance should be ≤ font_size * 0.35 ({:.2}), got {:.2}",
            style.font_size * 0.35,
            dot_advance
        );
    }

    /// [#2239] 괄호 narrow(0.3em)는 사다리 실측 폰트(휴먼명조/한양중고딕) 한정.
    /// 미실측(미등록) 폰트의 괄호는 0.5em 폴백 유지 — HY신명조·바탕 계열
    /// 0.5em(#2156 ASCII 폭 표) 회귀 방지.
    #[test]
    fn test_paren_narrow_is_font_conditioned() {
        let m = EmbeddedTextMeasurer;
        // 미등록·미실측 폰트: 괄호는 0.5em 폴백.
        let style = TextStyle {
            font_family: UNREGISTERED_FONT.to_string(),
            font_size: 13.333,
            ratio: 1.0,
            ..Default::default()
        };
        let positions = m.compute_char_positions("A(B", &style);
        let advance = positions[2] - positions[1];
        assert!(
            (advance - style.font_size * 0.5).abs() < 0.5,
            "미실측 폰트 '(' 는 0.5em 폴백이어야 함, got {:.2}",
            advance
        );
        // 한양중고딕(사다리 실측 '(' <= 0.29em): narrow 0.3em.
        let style_hy = TextStyle {
            font_family: "한양중고딕".to_string(),
            font_size: 13.333,
            ratio: 1.0,
            ..Default::default()
        };
        let positions_hy = m.compute_char_positions("A(B", &style_hy);
        let advance_hy = positions_hy[2] - positions_hy[1];
        assert!(
            advance_hy <= style_hy.font_size * 0.45,
            "한양중고딕 '(' 는 narrow(≤0.45em)여야 함, got {:.2}",
            advance_hy
        );
    }

    /// [Task #1735] 방점 U+302E/U+302F 는 렌더 경로에서 좁은 가운데 점(·)으로
    /// 치환·렌더되므로, 측정 폭도 narrow(≤0.35em)로 분류해 측정-렌더 폭 정합을
    /// 유지한다(0.5em 기본 폴백 방지).
    #[test]
    fn test_narrow_glyph_tone_marks() {
        let m = EmbeddedTextMeasurer;
        let style = TextStyle {
            font_family: UNREGISTERED_FONT.to_string(),
            font_size: 16.667,
            ratio: 1.0,
            ..Default::default()
        };
        for text in &["가\u{302E}나", "가\u{302F}나"] {
            let positions = m.compute_char_positions(text, &style);
            let advance = positions[2] - positions[1];
            assert!(
                advance <= style.font_size * 0.35,
                "tone mark advance should be ≤ font_size * 0.35 ({:.2}), got {:.2} for {:?}",
                style.font_size * 0.35,
                advance,
                text
            );
        }
    }

    #[test]
    fn test_narrow_glyph_period_and_colon() {
        let m = EmbeddedTextMeasurer;
        let style = TextStyle {
            font_family: UNREGISTERED_FONT.to_string(),
            font_size: 13.333,
            ratio: 1.0,
            ..Default::default()
        };
        for (ch, text) in &[('.', "A.B"), (':', "A:B")] {
            let positions = m.compute_char_positions(text, &style);
            let advance = positions[2] - positions[1];
            assert!(
                advance <= style.font_size * 0.35,
                "narrow '{}' advance should be ≤ font_size * 0.35 ({:.2}), got {:.2}",
                ch,
                style.font_size * 0.35,
                advance
            );
        }
    }

    #[test]
    fn test_non_narrow_char_unchanged() {
        // 회귀 방어: 영문 'A'·한글 '가' 는 narrow 분기에 해당하지 않아야 한다.
        let m = EmbeddedTextMeasurer;
        let style = TextStyle {
            font_family: UNREGISTERED_FONT.to_string(),
            font_size: 13.333,
            ratio: 1.0,
            ..Default::default()
        };
        // 'A' = Latin 반각 = font_size * 0.5 ≈ 6.67 유지
        let pos_a = m.compute_char_positions("AA", &style);
        let a_advance = pos_a[1] - pos_a[0];
        assert!(
            (a_advance - style.font_size * 0.5).abs() < 0.1,
            "Latin 'A' advance should remain font_size * 0.5 ({:.2}), got {:.2}",
            style.font_size * 0.5,
            a_advance
        );
        // '가' = CJK 전각 = font_size 유지
        let pos_k = m.compute_char_positions("가가", &style);
        let k_advance = pos_k[1] - pos_k[0];
        assert!(
            (k_advance - style.font_size).abs() < 0.1,
            "CJK '가' advance should remain font_size ({:.2}), got {:.2}",
            style.font_size,
            k_advance
        );
    }

    /// Issue #630: 등록된 한글 폰트(돋움체)에서 `·`(U+00B7) 가 전각으로 측정되어야
    /// 한컴 저장본 의 tab_extended 와 정합. `is_halfwidth_punct` 의 강제 반각
    /// 처리는 한컴 측정값과 8.67px(반각 1자) 차이 유발.
    #[test]
    fn test_630_middle_dot_full_width_in_registered_font() {
        let m = EmbeddedTextMeasurer;
        let style = TextStyle {
            font_family: "돋움체".to_string(),
            font_size: 17.333,
            ratio: 1.0,
            ..Default::default()
        };
        let positions = m.compute_char_positions("가\u{00B7}나", &style);
        assert!(positions.len() >= 3, "positions should have ≥ 3 entries");
        let dot_advance = positions[2] - positions[1];

        // 전각 = font_size (≈17.33px). 정정 전: 반각 (≈8.67px).
        // HWPUNIT 양자화 + 폰트 메트릭 미세 차이 허용 ±1.5px.
        let expected = style.font_size;
        assert!(
            (dot_advance - expected).abs() < 1.5,
            "DotumChe 의 `·` (U+00B7) advance 가 전각 (={:.2}) 으로 측정되어야 함, got {:.2}\n\
             정정 전: 반각 (≈{:.2}). is_halfwidth_punct 가 U+00B7 강제 반각 처리 (Issue #630).",
            expected,
            dot_advance,
            expected / 2.0
        );
    }

    #[test]
    /// [#6478] `「` 는 등록 폰트에서도 **전각**이다 — #2020 의 반각 기대를 뒤집었다.
    ///
    /// #2020 의 원 문서(여권신청서)를 한글 2022 로 다시 재니 돋움체 낫표가 전각이고
    /// (9.96pt → 폭 9.96), 설치된 어떤 폰트도 U+300C 를 반각으로 갖고 있지 않다
    /// (Windows batang/gulim 8종, 한컴 HBATANG/HDOTUM 모두 1.0 em).
    fn test_6478_corner_quote_is_fullwidth_in_registered_font() {
        let m = EmbeddedTextMeasurer;
        let style = TextStyle {
            font_family: "돋움체".to_string(),
            font_size: 13.333,
            ratio: 1.0,
            ..Default::default()
        };

        let positions = m.compute_char_positions("「여", &style);
        let quote_advance = positions[1] - positions[0];
        let hangul_advance = positions[2] - positions[1];

        assert!(
            quote_advance >= style.font_size * 0.9,
            "`「` 는 등록 폰트에서 전각 advance 로 측정되어야 함. got {:.2}",
            quote_advance
        );
        assert!(
            hangul_advance >= style.font_size * 0.9,
            "뒤따르는 한글은 전각 advance 를 유지해야 함. got {:.2}",
            hangul_advance
        );

        // [#6478] 바탕체도 같다 — 한글 2022 실측 BatangChe 14.00pt 선언에서
        // `「` 크기 14.04pt · 전진 14.04 (156509659 1쪽). 종전 rhwp 는 9.65pt /
        // 전진 6.65 로 반토막이었다.
        for face in ["바탕체", "굴림체", "궁서체"] {
            let style = TextStyle {
                font_family: face.to_string(),
                font_size: 18.667,
                ratio: 1.0,
                ..Default::default()
            };
            let positions = m.compute_char_positions("「여", &style);
            let adv = positions[1] - positions[0];
            assert!(
                adv >= style.font_size * 0.9,
                "{face} 의 `「` 도 전각이어야 함. got {adv:.2}"
            );
        }
    }

    /// [#7092] 가운뎃점 `·`(U+00B7) 폭은 **믿을 수 있는 표**에서만 글꼴 표를 따른다.
    ///
    /// 선행 가드(9d006fd03)는 전각으로 적힌 값을 모두 `.notdef` 위장으로 보고 0.3em 을
    /// 씌웠다. 한/글 정본이 입증한 범위만 푼다.
    ///
    /// - **HY신명조(TTF · 대체 없음)** — 글꼴 파일이 `periodcentered`(gid 20313 · 윤곽선
    ///   1개)를 1024/1024 로 갖고, 정본이 0.999em 이다(#7092 재현체 `·` 31회 전부 이 face).
    ///   표를 믿는다.
    /// - **신명 신신명조(HFT → HY신명조로 대체)** — 점선 리더 26점이 150.6px 칸에 들어간다
    ///   (`samples/issues/2809/jubo_20260104.hwp`). 전각이면 381px 라 불가능하다 → 좁힌다.
    /// - **휴먼명조** — 보정325의 독립 한컴 PDF208쪽과 HMKMM.TTF의 hmtx는
    ///   TrueType 가운뎃점이512/512 전각임을 확인한다. 명시적 TrueType 선택이
    ///   확인된 신뢰 경로는1.0em, 비신뢰 HFT 호환 경로는 종전0.3em을 유지한다.
    ///   작은따옴표의 별도 조판 규칙은 변경하지 않는다.
    /// - **휴먼고딕(TTF · 대체 없음)** — HMKMG의 실제 cmap/hmtx는 가운뎃점을
    ///   512/512로 갖는다. 규제분석의 독립 Print 10쪽도 1em이다.
    ///   검증된 프로그램 선택에서만 이 폭을 사용하며 비신뢰 경로는 유지한다.
    ///
    /// 대체 안 된 HFT 가 전각이라는 정본은 아직 없어 그 경우는 종전대로 좁힌다.
    #[test]
    fn test_b7_advance_follows_the_font_table_only_when_trusted() {
        let m = EmbeddedTextMeasurer;
        let advance = |family: &str, trusted: bool| {
            let style = TextStyle {
                font_family: family.to_string(),
                font_size: 20.0,
                ratio: 1.0,
                font_metric_trusted: trusted,
                ..Default::default()
            };
            let positions = m.compute_char_positions("가\u{00B7}나", &style);
            assert!(positions.len() >= 3, "세 글자의 원점이 모두 있어야 한다");
            (positions[2] - positions[1]) / style.font_size
        };
        for (family, trusted, expected_em) in [
            ("HY신명조", true, 1.0),
            ("HY신명조", false, 0.3),
            ("휴먼명조", true, 1.0),
            ("휴먼명조", false, 0.3),
            ("휴먼고딕", true, 1.0),
            ("휴먼고딕", false, 0.3),
            ("HYGothic-Medium", true, 1.0),
            ("HYGothic-Medium", false, 0.3),
            ("한양신명조", true, 0.384),
        ] {
            let em = advance(family, trusted);
            assert!(
                (em - expected_em).abs() < 0.05,
                "{family}(신뢰={trusted}) 가운뎃점 전진폭은 {expected_em}em 이어야 한다 — got {em:.3}em"
            );
        }
        // 같은 H2GTRM 프로그램과 독립 Print는 작은따옴표도 1em으로 확인한다.
        // 프로그램 형식을 확인하지 않은 HFT 호환 경로는 기존 좁은 폭을 유지한다.
        for (trusted, expected_em) in [(true, 1.0), (false, 0.3)] {
            let style = TextStyle {
                font_family: "HYGothic-Medium".into(),
                font_size: 20.0,
                ratio: 1.0,
                font_metric_trusted: trusted,
                ..Default::default()
            };
            for quote in ['‘', '’'] {
                let text = format!("가{quote}나");
                let positions = m.compute_char_positions(&text, &style);
                assert_eq!(
                    positions.len(),
                    text.chars().count() + 1,
                    "원문과 종료 경계 보존"
                );
                let em = (positions[2] - positions[1]) / style.font_size;
                assert!(
                    (em - expected_em).abs() < 0.05,
                    "검증된 HYGothic-Medium 작은따옴표 {quote}(신뢰={trusted})는 {expected_em}em — got {em:.3}em"
                );
            }
        }
    }

    // Stage 4 검증으로 native tab_type 정정 (정정 2) 은 회귀 발견되어 철회.
    // HWP5 의 `tab_extended[0]` 가 이미 right-tab 결과 위치 (= 우측 끝 - 한컴_seg_w)
    // 로 저장되어 있어 LEFT fallback 이 인코딩 의도와 정합. 본 테스트는 합성 데이터
    // 기반의 잘못된 가정 (RIGHT 정확 매치) 을 검증하던 것이라 삭제.
}
