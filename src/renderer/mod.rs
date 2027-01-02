//! 렌더링 엔진 모듈
//!
//! IR(Document Model) → 렌더 트리 → 백엔드 렌더링 파이프라인을 구현한다.
//! Renderer Trait으로 추상화하여 Canvas/SVG/HTML 백엔드를 선택할 수 있다.

use serde::Serialize;

use crate::model::control::Control;
use crate::model::paragraph::LineSeg;
use crate::model::style::{LineSpacingType, UnderlineType};

pub(crate) mod arabic_context;
pub(crate) mod arrow;
#[cfg(any(feature = "native-skia", target_arch = "wasm32"))]
pub(crate) mod bitmap_raster;
pub(crate) mod blank_band;
pub mod canvas;
pub mod canvas_text_font;
pub mod canvaskit_policy;
pub(crate) mod cell_grid;
pub(crate) mod cell_paragraph_spacing;
pub mod char_overlap;
pub mod composer;
mod conjoining_jamo;
pub(crate) mod footnote_frames;
#[cfg(target_arch = "wasm32")]
pub(crate) mod mipmap_sampling;
pub use conjoining_jamo::IsolatedJamoFont;
pub(crate) mod ellipse;
pub(crate) mod emphasis;
pub(crate) mod enclosed_pua_geometry;
pub(crate) mod endnote_spacing;
pub mod equation;
pub(crate) mod equation_tac_flow;
pub(crate) mod filled_path_bounds;
pub mod float_placement;
pub(crate) mod font_decision;
pub mod font_environment;
mod font_fallback;
pub mod font_metrics_data;
#[cfg(not(target_arch = "wasm32"))]
pub mod font_paths;
#[path = "font_rule_projections/layout_metric.rs"]
pub(crate) mod font_rule_layout_metric_projection;
#[path = "font_rule_projections/layout_name.rs"]
pub(crate) mod font_rule_layout_name_projection;
pub mod font_symbol_coverage;
pub mod form_appearance;
pub(crate) mod form_caption;
pub(crate) mod glyph_fit;
pub(crate) mod gradient_geometry;
pub(crate) mod hancom_pua;
pub mod height_cursor;
pub mod height_measurer;
pub(crate) mod hidden_pictures;
pub mod html;
pub(crate) mod hwp3_caption_host;
pub mod hyperlinks;
pub(crate) mod image_geometry;
pub(crate) mod image_header;
pub mod image_resolver;
pub(crate) mod implicit_symbol;
pub mod inline_flow;
pub(crate) mod kerning;
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub mod kitty;
pub mod layer_renderer;
pub mod layout;
pub(crate) mod layout_frame;
pub(crate) mod legacy_ascii_evidence;
pub(crate) mod legacy_font_advances;
pub(crate) mod legacy_font_outline;
pub(crate) mod line_style;
pub(crate) mod measured_glyph_supplier;
pub(crate) mod metafile_geometry;
#[cfg(not(target_arch = "wasm32"))]
pub mod native_webfonts;
pub(crate) mod note_marker;
pub(crate) mod note_separator;
pub(crate) mod object_alignment;
pub mod page_layout;
pub mod page_number;
pub mod pagination;
pub(crate) mod paint_order;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) mod partial_replay;
#[cfg(not(target_arch = "wasm32"))]
pub mod pdf;
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) mod pdf_accessibility;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod pdf_outline;
#[cfg(not(target_arch = "wasm32"))]
pub mod pdf_raster_fidelity;
mod physical_units;
pub(crate) mod placeholder_appearance;
pub(crate) mod print_picture_pen;
pub(crate) mod pua_glyph;
pub mod pua_oldhangul;
pub mod raster_pixels;
pub(crate) mod raster_stroke;
pub(crate) mod reflow_float_host_line;
pub(crate) mod reflow_spacing;
pub mod render_normalization;
pub mod render_tree;
pub mod scheduler;
pub mod script_metrics;
pub(crate) mod shaping;
pub(crate) mod shaping_composition;
pub(crate) mod shaping_context;
pub(crate) mod shaping_paragraph;
pub(crate) mod shaping_publication;
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub mod sixel;
pub(crate) mod stored_frame_boundary;
pub(crate) mod stored_picture_metrics;
mod stroke_pattern;
pub(crate) mod symbol_slot_supply;
pub(crate) use stroke_pattern::char_outline_stroke;
pub(crate) mod table_row_frame;
pub(crate) mod text_font_coverage;
pub mod text_font_presentation;
pub(crate) mod text_glyph_visibility;
pub(crate) mod text_ink;
pub(crate) mod text_italic;
// Q4-D1 registers the exact-source-bound vertical owner while all product
// layout/publication callers remain closed until their own approved slices.
pub(crate) mod anisotropic_sampling;
pub(crate) mod contextual_text;
pub(crate) mod cubic_sampling;
pub mod native_pua_fonts;
pub(crate) mod out_of_range_char_size;
pub(crate) mod pdf_stroke;
pub(crate) mod print_image_sampling;
pub(crate) mod print_raster;
#[doc(hidden)]
pub use print_raster::resample_print_frame;
#[allow(dead_code)]
pub(crate) mod shaping_vertical;
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub mod skia;
pub mod space_compression;
pub(crate) mod static_svg;
#[cfg(any(feature = "native-skia", target_arch = "wasm32"))]
pub(crate) mod static_svg_raster;
pub(crate) mod stored_control_frame;
pub(crate) mod stored_float_anchor;
mod stored_line_ladder;
pub(crate) mod stored_page_origin;
pub mod style_resolver;
pub mod supplemental_metrics;
pub mod svg;
mod svg_buffer;
pub mod svg_fragment;
pub mod svg_layer;
pub(crate) mod tab_leader;
pub(crate) mod text_decoration;
pub(crate) mod text_direction;
pub(crate) mod text_transform;
pub use text_direction::{BidiLayout, BidiVisualRun};
pub mod typeset;
#[cfg(target_arch = "wasm32")]
pub mod web_canvas;

use crate::model::ColorRef;

/// 렌더링 백엔드 종류
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RenderBackend {
    /// Canvas 2D API (1차)
    Canvas,
    /// SVG 엘리먼트 생성 (2차)
    Svg,
    /// HTML DOM 생성 (3차)
    Html,
}

impl RenderBackend {
    /// 문자열로부터 백엔드 파싱
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "canvas" => Some(RenderBackend::Canvas),
            "svg" => Some(RenderBackend::Svg),
            "html" => Some(RenderBackend::Html),
            _ => None,
        }
    }
}

/// 탭 정지 (렌더링용)
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TabStop {
    /// 절대 위치 (px, 단 시작 기준)
    pub position: f64,
    /// 탭 종류 (0=왼쪽, 1=오른쪽, 2=가운데, 3=소수점)
    pub tab_type: u8,
    /// 채움 종류 (0=없음, 1=실선, 2=파선, 3=점선)
    pub fill_type: u8,
}
crate::storage::clone_fields!(TabStop, {position, tab_type, fill_type});

/// 탭 리더(채움 기호) 렌더링 정보
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TabLeaderInfo {
    /// 리더 시작 x (run 내 상대 좌표)
    pub start_x: f64,
    /// 리더 끝 x (run 내 상대 좌표)
    pub end_x: f64,
    /// 채움 종류 (1=실선, 2=파선, 3=점선)
    pub fill_type: u8,
}
crate::storage::clone_fields!(TabLeaderInfo, {start_x, end_x, fill_type});

pub(crate) fn clamp_tab_leader_end_x(
    text: &str,
    char_positions: &[f64],
    leader: &TabLeaderInfo,
    font_size: f64,
) -> f64 {
    let content_stop = text.chars().enumerate().find_map(|(i, ch)| {
        if ch != '\t'
            && !ch.is_whitespace()
            && i < char_positions.len()
            && char_positions[i] > leader.start_x + 0.5
        {
            Some(char_positions[i] - font_size * 0.25)
        } else {
            None
        }
    });
    content_stop
        .map(|stop| stop.min(leader.end_x).max(leader.start_x))
        .unwrap_or(leader.end_x)
}

/// 글꼴 원래 하이픈 폭이 저장 글자 간격보다 커서 연속 하이픈이 실선으로
/// 겹칠 때만, 각 글자의 짧은 획을 그릴 공통 기하를 돌려준다.
/// 글자마다 별도 획을 남겨 한컴 출력의 파선과 문자 소유를 보존한다.
pub(crate) fn overlapping_dash_leader_segment(
    text: &str,
    style: &TextStyle,
    char_index: usize,
    positions: &[f64],
    font_size: f64,
) -> Option<(f64, f64, f64, f64)> {
    if style.shadow_type > 0 || style.outline_type > 0 || style.emboss || style.engrave {
        return None;
    }
    let face = style
        .font_family
        .split(',')
        .next()?
        .trim()
        .trim_matches(['\'', '"']);
    if face != "한양신명조" || positions.len() <= char_index + 1 {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.get(char_index) != Some(&'-') {
        return None;
    }
    let left = chars[..char_index]
        .iter()
        .rev()
        .take_while(|ch| **ch == '-')
        .count();
    let right = chars[char_index + 1..]
        .iter()
        .take_while(|ch| **ch == '-')
        .count();
    if left + right + 1 < 3 {
        return None;
    }
    let advance = positions[char_index + 1] - positions[char_index];
    // 저장 폭 표는 좁은 획(588/1024em)을 쓰지만 실제 SVG 글꼴은
    // H2MJSM의 넓은 하이픈(853/1024em)을 칠한다. 겹침 판정은 칠할
    // 글꼴의 폭으로 해야 한다.
    let metric =
        font_metrics_data::find_metric_decision("HYSinMyeongJo-Medium", style.bold, style.italic)?;
    let natural_width =
        f64::from(metric.metric.get_width('-')?) * font_size / f64::from(metric.metric.em_size);
    if advance <= 0.0 || natural_width <= advance + 0.25 {
        return None;
    }
    // 두 한컴 Print 원본의 실제 선분은 일반 서체 기준선에서 약 0.36em 위다.
    // 굵게·기울임은 별도 잉크 근거가 없으므로 기존 위치를 유지한다.
    // 길이는 저장 advance 안에서만 남긴다.
    let end = (font_size * 0.38).min(advance * 0.7);
    let rise = if style.bold || style.italic {
        0.43
    } else {
        0.36
    };
    Some((0.0, end, -font_size * rise, font_size * 0.054))
}

/// Backend replay 직전의 optional scalar positions를 한 번 더 검증한다.
///
/// `TextRunNode` accessor와 positioned `Renderer` 직접 호출이 같은 bounded
/// 계약을 소비하도록 하는 단일 판정이다. 문자열 projection으로 scalar 수가
/// 달라지거나 payload가 손상되면 해당 run 전체를 K0로 되돌린다.
pub(crate) fn validated_replay_positions<'a>(
    replay_text: &str,
    positions: Option<&'a [f64]>,
) -> Option<&'a [f64]> {
    let positions = positions?;
    let max_scalars = kerning::MAX_KERNING_RUN_CODE_POINTS;
    if positions.len() > max_scalars.saturating_add(1) {
        return None;
    }
    let scalar_count = replay_text.chars().take(max_scalars + 1).count();
    if scalar_count > max_scalars || positions.len() != scalar_count.saturating_add(1) {
        return None;
    }
    if positions.first().copied() != Some(0.0)
        || positions
            .iter()
            .any(|position| !position.is_finite() || *position < 0.0)
        || positions.windows(2).any(|pair| pair[0] > pair[1])
    {
        return None;
    }
    Some(positions)
}

pub(crate) fn replay_positions_or_compute<'a>(
    replay_text: &str,
    style: &TextStyle,
    positions: Option<&'a [f64]>,
) -> std::borrow::Cow<'a, [f64]> {
    validated_replay_positions(replay_text, positions)
        .map(std::borrow::Cow::Borrowed)
        .unwrap_or_else(|| {
            std::borrow::Cow::Owned(layout::compute_char_positions(replay_text, style))
        })
}

pub(crate) use glyph_fit::glyph_fit_positions;

// 출력 backend와 기존 unit 검사의 공통 진입점은 유지한다.
pub(crate) fn canvas_cluster_fit(
    style: &TextStyle,
    cluster: &str,
    layout_cluster_advance: f64,
    visual_width: f64,
    ink: Option<(f64, f64)>,
    pin_ascii_advance: bool,
) -> Option<(f64, f64)> {
    glyph_fit::canvas_cluster_fit(
        style,
        cluster,
        layout_cluster_advance,
        visual_width,
        ink,
        pin_ascii_advance,
    )
}

fn has_no_unjustified_leading_spaces(count: &usize) -> bool {
    *count == 0
}

/// 텍스트 렌더링 스타일
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TextStyle {
    /// 리터럴 U+00AD는 표시 글리프와 원문 전진을 분리한다.
    #[serde(skip)]
    pub literal_soft_hyphen: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_paint: Option<crate::model::text_paint::TextPaintStyle>,
    /// 리터럴 숫자 폭 공백. HWP 고정폭 빈칸 제어 문자와 구분한다.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub literal_figure_space: bool,
    /// 리터럴 공백에 선택한 실제 슬롯 프로그램의 전진폭(em).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub literal_figure_space_em: Option<f64>,
    /// 혼자 남은 하위 서로게이트에서 온 `□`. 한/글처럼 글리프만 그리고 전진하지 않는다.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unpaired_low_surrogate: bool,
    /// 원본과 분리된 세션의 첨자 조판 계약이다.
    #[serde(skip)]
    pub script_metrics: script_metrics::ScriptMetricsContract,
    /// 원본 표 33의 signed 그림자 간격. 세션 paint에서만 사용한다.
    #[serde(skip)]
    pub shadow_offset_percent: Option<[i8; 2]>,
    /// 공통 paint가 실제 공급 글꼴로 해소한 연속 그림자다.
    #[serde(skip)]
    pub continuous_shadow: Option<crate::paint::text_shadow::ContinuousTextShadow>,
    /// 호스트가 실제 paint에 준비한 글꼴의 원 PUA 표시·전진 계약이다.
    #[serde(skip)]
    pub native_pua_metrics: Option<std::sync::Arc<native_pua_fonts::NativePuaMetrics>>,
    /// Native paint가 실제 공급한 OTF의 세션 전진폭.
    #[serde(skip)]
    pub native_otf_metrics: Option<std::sync::Arc<native_pua_fonts::NativeOtfMetrics>>,
    /// 글줄 전체에서 계산한 표시 방향. 모델/저장 스타일과 논리 전진은 바꾸지 않는다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bidi_layout: Option<BidiLayout>,
    /// 앞 run에서 시작한 같은 원문 자소의 첫 조각에는 강조점을 중복하지 않는다.
    pub emphasis_skip_first_cluster: bool,
    /// 실제 글줄의 최대 글꼴 크기. 위 밑줄은 비장식 글자도 포함한 이 크기를 따른다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_underline_font_size: Option<f64>,
    /// 같은 원본 글자 모양 구간의 위 밑줄·아래 일점쇄선에서 이미 소비한 가로 길이.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_underline_phase: Option<f64>,
    /// [#10202] 같은 글줄의 글자처럼 취급 개체가 실제로 놓인 아래 끝의 기준선 아래 거리(px).
    /// 아래 밑줄은 글자의 하강 높이와 이 거리 중 더 아래에 놓인다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub underline_line_descent: Option<f64>,
    /// Session-only glyph metrics; never part of document/style serialization.
    #[serde(skip)]
    pub supplemental_metrics:
        Option<std::sync::Arc<supplemental_metrics::SupplementalMetricSnapshot>>,
    /// 출력 세대가 독립 중성·종성에 선택한 무전진 프로그램. 세션 속성이다.
    #[serde(skip)]
    pub isolated_jamo_font: Option<IsolatedJamoFont>,
    /// 같은 줄의 측정·배치가 공유하는 세션 한정 공백 결과다.
    #[serde(skip)]
    pub space_compression: Option<space_compression::SpaceCompression>,
    /// 글꼴 이름
    pub font_family: String,
    /// 글꼴 크기 (px)
    pub font_size: f64,
    /// 저장 글줄 없이 생성한 텍스트의 원본 글자 폭을 paint에도 적용한다.
    /// HFT 자동 쪽번호는 HFT 메트릭으로 정렬하므로 대체 TTF의 자연 폭을
    /// 그대로 그리면 숫자·장식의 점유 폭이 달라진다. 본문은 기존 계약을 쓴다.
    #[serde(skip_serializing)]
    pub fixed_glyph_advances: bool,
    /// 표시용 대체 face와 구분한 원본 언어 슬롯의 HFT 선언이다.
    #[serde(skip_serializing)]
    pub source_font_is_hft: bool,
    /// 원본 언어 슬롯에 선언한 HFT 프로그램의 기호 글리프 묶음(#8315).
    #[serde(skip)]
    pub hft_symbol_program: symbol_slot_supply::HftSymbolProgram,
    /// 유형 미상과 구별한 원본 언어 슬롯의 명시적 TTF 선언이다.
    #[serde(skip_serializing)]
    pub source_font_is_ttf: bool,
    /// 한글과 영문 슬롯이 서로 다른 원본 프로그램을 명시한 글자 모양이다.
    /// 한글 슬롯에 휴먼명조 원본 프로그램을 확정한 문서는 제외한다.
    #[serde(skip)]
    pub source_latin_slot_differs: bool,
    #[serde(skip)]
    pub fallback_heavy_face: bool,
    /// 실제 원본 주 프로그램 선택. 같은 글리프의 실제 공급자와 대조한다.
    #[serde(skip)]
    pub selected_primary_font_program: Option<font_environment::FontProgramIdentity>,
    /// 독립 출력에서 굵기 전진이 확인된 원본 글꼴 프로그램 선언이다.
    #[serde(skip_serializing)]
    pub source_verified_hft_bold_tracking: bool,
    /// HWP3 원본의 HFT 굵기 전진 계약을 적용한다.
    #[serde(skip_serializing)]
    pub source_hwp3_hft_bold: bool,
    /// 한양신명조의 숫자와 기호가 원본 전진을 유지하며 윤곽만 굵어지는 경우다.
    #[serde(skip)]
    pub hanyang_fallback_ink: bool,
    /// 휴먼명조의 전진에 적용할 세션의 한컴 2024 조판 여부다.
    #[serde(skip)]
    pub hangul2024_layout: bool,
    /// 한컴 2018 이후 저장본에서 원본 프로그램이 지정되지 않은 기호 슬롯의
    /// 한컴바탕 대체 전진 조건. 기존 삼각 기호와 굵은 en dash에 적용한다.
    #[serde(skip)]
    pub modern_hft_triangle_advance: bool,
    /// 저장 기호 슬롯의 한양신명조 U+2027에 적용하는 원본 반각 전진 계약.
    #[serde(skip)]
    pub legacy_hft_symbol_point: bool,
    /// 한/글 2007 HWP5의 음수 자간 원형 기호에 원본 전진을 사용한다.
    pub preserve_hwp2007_hft_round_marker: bool,
    /// 실제 공급 글꼴에서 확인한 합성 굵기 전진. 출력 세션 안에서만 사용한다.
    #[serde(skip_serializing)]
    pub h2gtrm_faux_bold_tracking: bool,
    /// 저장 줄 재현에만 사용하는 한글 음절의 굵기 전진.
    #[serde(skip)]
    pub replay_hangul_bold: bool,
    /// 원본 글자 스타일에서 크기를 해소했는지. 명시적인 0과 미지정을 구별한다.
    #[serde(skip_serializing)]
    pub resolved_font_size: bool,
    /// 공통 Print paint가 확정한 표시 em. 원본 크기·조판 전진은 유지한다.
    #[serde(skip)]
    pub print_ink_font_size: Option<f64>,
    /// 원본 언어 슬롯의 글자 위치(%). 0은 기존 직렬화와 같이 생략한다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_position: Option<i8>,
    /// 유지된 원본 HFT의 인쇄 paint 좌표 계약. 논리 조판/전진 폭과 별개다.
    #[serde(skip_serializing)]
    pub hft_print_frame: bool,
    /// 명시적 원본 TTF 또는 검증된 세션 TTF의 text device 좌표 계약.
    /// 원문 유형을 추정하지 않으며 Type3 그래픽의 fill 상태와 구분한다.
    #[serde(skip_serializing)]
    pub print_text_device_frame: bool,
    /// 원 TTF의 전진을 유지하면서 인쇄 DC의 현재 좌표 정밀도로 윤곽을 그린다.
    #[serde(skip_serializing)]
    pub source_dc_frame: bool,
    /// 명시적으로 선택한 실제 프로그램의 잉크 폭. 논리 전진과 구분한다.
    #[serde(skip_serializing)]
    pub preserve_glyph_ink: bool,
    /// 자연 프로그램의 전진을 명시적으로 선택했는지. 윤곽 폭 보존과 별개다.
    #[serde(skip)]
    pub natural_program_metrics: bool,
    /// 대체 잉크 원본의 확인된 숫자 전진을 공통 측정에 전달한다.
    #[serde(skip)]
    pub latin_decimal_halfwidth: bool,
    /// 글자 색상
    pub color: ColorRef,
    /// 진하게
    pub bold: bool,
    /// 기울임
    pub italic: bool,
    /// 밑줄 위치 (None/Bottom/Top)
    pub underline: UnderlineType,
    /// 취소선
    pub strikethrough: bool,
    /// 문서가 kerning pair positioning을 요청했는지 여부.
    ///
    /// `false`는 기존 layer-tree 직렬화에서 생략해 kerning-off schema와
    /// byte baseline을 보존한다. 실제 pair adjustment는 공통 measurement
    /// decision이 exact font capability를 확인한 뒤 별도로 결정한다.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub kerning: bool,
    /// 자간 (px)
    pub letter_spacing: f64,
    /// 장평 비율 (1.0 = 100%, 0.8 = 80%)
    pub ratio: f64,
    /// 기본 탭 간격 (px, 0이면 font_size 기반 fallback)
    pub default_tab_width: f64,
    /// 커스텀 탭 정지 목록 (position 오름차순)
    pub tab_stops: Vec<TabStop>,
    /// 문단 오른쪽 끝 자동 탭 여부
    pub auto_tab_right: bool,
    /// 문단 왼쪽 자동 탭의 단 기준 위치. 저장 hint와 줄 채움이 같은 정지를 쓴다.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_left_tab_position: Option<f64>,
    /// 사용 가능 너비 (px, auto_tab_right 계산용)
    pub available_width: f64,
    /// 단 시작으로부터 run 시작 위치 (탭 절대좌표 변환용)
    pub line_x_offset: f64,
    /// 단 시작으로부터 텍스트 영역 시작 위치 (effective_margin_left, px).
    /// auto_tab_right 의 col-relative 위치 = text_start_offset + available_width.
    /// [Task #874] 종전 find_next_tab_stop 의 auto_right 반환값(=available_width) 은
    /// 텍스트-시작-상대 좌표였으나, 호출자(compute_char_positions / pending_right_tab)
    /// 가 col-relative 로 해석해 effective_margin_left 만큼 좌측으로 밀린 정렬 발생.
    /// 본 필드로 변환 보정.
    pub text_start_offset: f64,
    /// auto_tab_right + 다음 run-경계 cross 시 우측 정렬 블록의 총 폭 (px).
    /// composer 가 lang/script 경계로 run 을 쪼개면 (예: "F3→Alt+I" → "F3"/"→"/"Alt+I")
    /// `measure_segment_from` 이 현재 run 의 post-tab chars 만 측정하여 seg_w 가
    /// 과소되고, 우측 정렬이 무너진다. paragraph_layout 에서 line 내 후속 runs 합산
    /// 을 미리 계산해 주입한다. None 이면 기존 동작 (현재 run 내부 측정).
    pub right_tab_block_width_override: Option<f64>,
    /// 탭 리더 정보 (compute_char_positions 후 채움)
    pub tab_leaders: Vec<TabLeaderInfo>,
    /// HWPX 인라인 탭 확장 데이터 ([width, leader, type, ...])
    pub inline_tabs: Vec<[u16; 7]>,
    /// 양쪽 정렬용: 공백 문자당 추가 간격 (px)
    pub extra_word_spacing: f64,
    /// 이 런 앞부분의 분배 제외 문자 수. 선행 공백과 자동 탭 앞 항목 번호는
    /// 원래 전진 폭을 보존하며 뒤 본문의 양쪽 정렬 여분을 받지 않는다.
    #[serde(skip_serializing_if = "has_no_unjustified_leading_spaces")]
    pub unjustified_leading_spaces: usize,
    /// 배분/나눔 정렬용: 글자당 추가 간격 (px)
    pub extra_char_spacing: f64,
    /// 한 줄 셀의 문자·탭 원점 배율. 글리프의 장평과는 독립이다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell_advance_scale: Option<f64>,
    /// Task #352: dash leader (3+ 연속 '-') 시퀀스의 글자당 추가 간격 (px).
    /// PDF 와 같이 라인 슬랙을 dash leader 가 흡수하도록 하여, 공백 분배
    /// 부담을 줄이고 자연스러운 단어 간격을 유지한다. 0 이면 미적용.
    pub extra_dash_advance: f64,
    /// 외곽선 종류 (0=없음, 1~6=종류)
    pub outline_type: u8,
    /// 그림자 종류 (0=없음, 1=비연속, 2=연속)
    pub shadow_type: u8,
    /// 그림자 색
    pub shadow_color: ColorRef,
    /// 그림자 X 오프셋 (px)
    pub shadow_offset_x: f64,
    /// 그림자 Y 오프셋 (px)
    pub shadow_offset_y: f64,
    /// 양각
    pub emboss: bool,
    /// 음각
    pub engrave: bool,
    /// 위 첨자
    pub superscript: bool,
    /// 아래 첨자
    pub subscript: bool,
    /// 강조점 종류 (0=없음, 1~6)
    pub emphasis_dot: u8,
    /// 밑줄 모양 (표 27 선 종류, 0=실선 ~ 10=삼중선)
    pub underline_shape: u8,
    /// 취소선 모양 (표 27 선 종류, 0=실선 ~ 10=삼중선)
    pub strike_shape: u8,
    /// 밑줄 색상
    pub underline_color: ColorRef,
    /// 취소선 색상
    pub strike_color: ColorRef,
    /// 음영 색 (형광펜, 0xFFFFFF = 없음)
    pub shade_color: ColorRef,
    /// [#7092] 이 run 의 메트릭 표를 그 글꼴 자신의 폭으로 믿을 수 있는지
    /// (TTF 선언 · 대체 없음). 모르면 거짓 — 종전의 보수적 측정을 따른다.
    ///
    /// 영문 구두점의 측정과 인쇄용 기호 윤곽 선택에 쓴다. 레이어 트리 직렬화에는 포함하지 않는다.
    #[serde(skip_serializing)]
    pub font_metric_trusted: bool,
    /// 명시된 glyphFallbacks의 자연 전진폭 선택. 기본 paint 공급은 해당하지 않는다.
    #[serde(skip_serializing)]
    pub glyph_fallback_advance_explicit: bool,
    /// 같은 글자 모양의 영문 슬롯을 굴림 프로그램이 공급한다(문서 선언 또는 인쇄 환경).
    /// 기호 슬롯 HFT 에 없는 글머리표를 한컴이 그 굴림으로 그리는 환경을 구분한다.
    #[serde(skip_serializing)]
    pub latin_slot_gulim_supply: bool,
    /// 한글 슬롯에 문서가 명시한 한컴바탕 대체 프로그램의 소유 여부.
    #[serde(skip_serializing)]
    pub hangul_declares_batang_substitute: bool,
    /// 초기 HWP5의 휴먼명조·HCI Poppy 조합이 U+2022에 쓰는 한컴바탕 대체.
    #[serde(skip_serializing)]
    pub early_batang_bullet: bool,
    /// [#7391] 폭을 잴 때만 `font_family` 대신 쓸 face 이름.
    ///
    /// legacy-latin 폴백은 표시할 글꼴이 없는 환경을 위해 라틴 face 를 한글 face 로
    /// 보낸다(`AmeriGarmnd BT` → `HY견명조`). 표시로는 뜻이 있어도 폭은 범주가 다르다.
    /// rhwp 가 선언 face 자신의 표를 이미 가진 경우에만 그 이름이 들어오며, 근거는
    /// [`crate::renderer::style_resolver::ResolvedCharStyle::font_families_metric_face`] 에 있다.
    ///
    /// 측정 결정에만 쓴다 — 레이어 트리 직렬화 바이트를 보존하려고 직렬화에서 뺀다.
    #[serde(skip_serializing)]
    pub metric_font_family: Option<String>,
    /// 확인된 원본 글리프만 사용하는 부분 메트릭. 미확인 글자는 표시 face에 남는다.
    /// 불변 이름을 공유하여 런 복제와 enum의 인라인 메모리를 줄인다.
    #[serde(skip_serializing)]
    pub original_glyph_metric_family: Option<std::sync::Arc<String>>,
    /// [#7387] 명시적으로 확인한 공백 전진폭(em). 주로
    /// `CharShape.use_font_space`가 켜진 run의 **영문 슬롯** 글꼴 폭이며,
    /// 저장 문서의 독립 출력에서 다른 폭이 확인되면 프로필이 덮어쓸 수 있다.
    /// `None`이면 아래 일반 글꼴 측정 규칙을 따른다.
    ///
    /// 한/글은 이 속성이 켜지면 공백을 반각이 아니라 영문 슬롯 글꼴의 제 공백
    /// 글리프 전진폭으로 전진시킨다. `1382000_domestic_violence_survey` 정본
    /// (`Hwp 2018 11.0.0.1623`)의 같은 문서·같은 쪽 대조가 값을 말한다 —
    /// 미정렬 줄만 골라 charPr 에 붙여 재면:
    ///
    /// ```text
    ///   ufs=0  charPr 12  자간 0   n=37   0.500 em   (반각 그대로)
    ///   ufs=0  charPr 6·33 자간 -5 n=729  0.469 em   (0.5 x 0.95)
    ///   ufs=1  charPr 65·54·53·59  자간 0 n=763  0.337 em
    ///   ufs=1  charPr 24  자간 0   n=18   0.337 em
    ///   ufs=1  charPr 26  자간 0   n=38   0.489 em  <- 영문 슬롯이 휴먼명조
    /// ```
    ///
    /// 마지막 줄이 상수가 아님을 말한다: 같은 `ufs=1` 이라도 영문 슬롯이 대체 없이
    /// 쓰인 휴먼명조면 그 글꼴의 제 공백 0.5 em 이 나오고, Batang 으로 대체된
    /// 슬롯이면 0.333 em(341/1024)이 나온다.
    ///
    /// 영문 슬롯 `KoPub바탕체 Light`(charPr 53·54·59·65 …)는 KoPub 을 **설치한**
    /// 환경의 같은 문서 정본(`Hwp 2020`, KoPub 서브셋 내장)에서는 연속 공백 덩어리가
    /// 0.312 em 으로, 그 글꼴의 공백 312/1000 그대로다. 위 0.337 은 KoPub 이 없는
    /// 환경의 대체 결과로 보이며, rhwp 는 선언 face 의 표를 쓴다(KoPub 전용 표).
    ///
    /// 측정 결정에만 쓴다 — 레이어 트리 직렬화 바이트를 보존하려고 직렬화에서 뺀다.
    #[serde(skip_serializing)]
    pub font_space_em: Option<f64>,
    /// 공백 전진값이 글꼴 폭이 아니라 상속 언어의 반각 환산값인지 구분한다.
    #[serde(skip_serializing)]
    pub inherited_half_space_em: bool,
    /// 줄 구성에서 선택한 반각 공백 규칙. 원문의 useFontSpace와 구별한다.
    #[serde(skip_serializing)]
    pub layout_half_space: bool,
    /// 반각 공백의 기준 em을 현재 언어 슬롯의 em으로 환산한 비율.
    /// 영문 상대 크기를 바꾸어도 한글 슬롯의 반각 전진은 유지한다.
    #[serde(skip_serializing)]
    pub layout_half_space_em: Option<f64>,
    /// 실제 새 줄 구성의 메트릭인지. 공백 규칙과 별도로 측정·배치가 공유한다.
    #[serde(skip_serializing)]
    pub regenerated_font_metrics: bool,
    /// [#7051] 이 run 의 글꼴이 **HFT 한글 전용 face** 라서 대체됐는지
    /// (`FontSubstitutionBoundary::Hft`). 그런 글꼴의 ASCII 는 한컴이 반각(`em/2`)으로
    /// 전진시키므로 대체 글꼴의 비례 폭을 그대로 쓰면 안 된다. 진짜 영문 HFT
    /// (`LegacyLatin` 경계 — HCI Poppy·BT 계열·영문 안상수체)는 여기 들어오지 않는다.
    ///
    /// 측정 결정에만 쓴다 — 레이어 트리 직렬화 바이트를 보존하려고 직렬화에서 뺀다.
    #[serde(skip_serializing)]
    pub hft_hangul_face: bool,
    /// 현재 언어 슬롯의 표시 face가 한글 HFT에서 치환됐는지.
    /// ASCII 반각 폭의 문서별 수용 조건과 무관한 원본 글꼴 출처다.
    /// 그리기 변환은 이 값을 쓰고, 폭 측정은 위 hft_hangul_face를 유지한다.
    #[serde(skip_serializing)]
    pub hft_font_face: bool,
    /// 원본 한글 HFT 기호 슬롯의 전각 폭 보존 여부. ASCII 반각 판정과 별개다.
    #[serde(skip_serializing)]
    pub hft_fullwidth_dot: bool,
    /// 기호별 한컴바탕 대체를 확인한 원본 글꼴 선언이다.
    #[serde(skip_serializing)]
    pub batang_substitute: symbol_slot_supply::BatangSubstituteSource,
    /// [#7418] 이 run 이 한글 슬롯이고 글자 모양이 `ascii_punct_latin_slot` 이면, ASCII
    /// 구두점을 잴 때 쓸 **영문 슬롯**의 기본 메트릭. run 을 쪼개지 않고 글자 단위로 폭만
    /// 영문 슬롯으로 잰다(#7051 HFT 반각 ASCII 와 같은 자리). 양쪽 정렬 여분 등 배치가 얹는
    /// 값은 run 의 것을 그대로 쓴다.
    ///
    /// 측정 결정에만 쓴다 — 레이어 트리 직렬화 바이트를 보존하려고 직렬화에서 뺀다.
    #[serde(skip_serializing)]
    pub ascii_punct_latin: Option<Box<LatinSlotMetrics>>,
}
crate::storage::clone_fields!(TextStyle, {hft_symbol_program, literal_soft_hyphen, text_paint, continuous_shadow, inherited_half_space_em, script_metrics, shadow_offset_percent, space_compression, literal_figure_space, literal_figure_space_em, unpaired_low_surrogate, native_pua_metrics, native_otf_metrics, bidi_layout, emphasis_skip_first_cluster, top_underline_font_size, top_underline_phase, underline_line_descent, supplemental_metrics, isolated_jamo_font, font_family, font_size, fixed_glyph_advances, source_font_is_hft, source_font_is_ttf, source_latin_slot_differs, fallback_heavy_face, selected_primary_font_program, source_verified_hft_bold_tracking, source_hwp3_hft_bold, hanyang_fallback_ink, hangul2024_layout, modern_hft_triangle_advance, legacy_hft_symbol_point, preserve_hwp2007_hft_round_marker, h2gtrm_faux_bold_tracking, replay_hangul_bold, resolved_font_size, print_ink_font_size, font_position, hft_print_frame, print_text_device_frame, source_dc_frame, preserve_glyph_ink, natural_program_metrics, latin_decimal_halfwidth, color, bold, italic, underline, strikethrough, kerning, letter_spacing, ratio, default_tab_width, tab_stops, auto_tab_right, auto_left_tab_position, available_width, line_x_offset, text_start_offset, right_tab_block_width_override, tab_leaders, inline_tabs, extra_word_spacing, unjustified_leading_spaces, extra_char_spacing, cell_advance_scale, extra_dash_advance, outline_type, shadow_type, shadow_color, shadow_offset_x, shadow_offset_y, emboss, engrave, superscript, subscript, emphasis_dot, underline_shape, strike_shape, underline_color, strike_color, shade_color, font_metric_trusted, glyph_fallback_advance_explicit, latin_slot_gulim_supply, hangul_declares_batang_substitute, early_batang_bullet, metric_font_family, original_glyph_metric_family, font_space_em, layout_half_space, layout_half_space_em, regenerated_font_metrics, hft_hangul_face, hft_font_face, hft_fullwidth_dot, batang_substitute, ascii_punct_latin});

/// [#7418] 영문 슬롯의 기본 메트릭 — [`TextStyle::ascii_punct_latin`] 참조.
#[derive(Debug, Clone, PartialEq)]
pub struct LatinSlotMetrics {
    pub font_family: String,
    /// 영문 슬롯이 실제 선택한 OTF의 글리프별 전진.
    pub native_otf_metrics: Option<std::sync::Arc<native_pua_fonts::NativeOtfMetrics>>,
    pub metric_font_family: Option<String>,
    /// 확인된 원본 글리프만 사용하는 부분 메트릭. 미확인 글자는 표시 face에 남는다.
    /// 불변 이름을 공유하여 런 복제와 enum의 인라인 메모리를 줄인다.
    pub original_glyph_metric_family: Option<std::sync::Arc<String>>,
    pub font_metric_trusted: bool,
    /// [#8079] 영문 슬롯의 선언 face 가 HFT 프로그램인지 — [`TextStyle::source_font_is_hft`] 와 같은 뜻.
    pub source_font_is_hft: bool,
    /// 영문 슬롯의 명시적 TTF 선언이다.
    pub source_font_is_ttf: bool,
    pub selected_primary_font_program: Option<font_environment::FontProgramIdentity>,
    pub source_verified_hft_bold_tracking: bool,
    /// 영문 슬롯의 한양신명조가 윤곽만 굵어지는지 — [`TextStyle::hanyang_fallback_ink`] 참조.
    pub hanyang_fallback_ink: bool,
    pub letter_spacing: f64,
    pub ratio: f64,
}

crate::storage::clone_fields!(LatinSlotMetrics, {font_family, native_otf_metrics, metric_font_family, original_glyph_metric_family, font_metric_trusted, source_font_is_hft, source_font_is_ttf, selected_primary_font_program, source_verified_hft_bold_tracking, hanyang_fallback_ink, letter_spacing, ratio});
crate::storage::clone_copy!(crate::model::style::UnderlineType);

/// 위첨자/아래첨자 글리프를 그릴 때 적용하는 본문 대비 글꼴 크기 배율.
pub const SCRIPT_FONT_SCALE: f64 = 0.7;
/// 위첨자 baseline 상향 이동량 (본문 글꼴 크기 대비 em).
pub const SUPERSCRIPT_RISE_EM: f64 = 0.3;
/// 아래첨자 baseline 하향 이동량 (본문 글꼴 크기 대비 em).
pub const SUBSCRIPT_DROP_EM: f64 = 0.15;

/// 독립 한/글 Print의 합성 굵기 `w / Tf`; Native와 Canvas가 같은 값을 소비한다.
pub(crate) const HANCOM_FAUX_BOLD_STROKE_EM: f64 = 0.02;

/// 합성 볼드 획 굵기(px) — 실제 Bold 메트릭이 없는 face 의 볼드 요청에만.
///
/// 한/글 2022 는 Bold face 가 없는 face 의 볼드를 PDF `2 Tr`(fill+stroke)로
/// 내보내고 선 굵기를 **글꼴·크기 불문 `0.02 em`** 으로 준다. 표본
/// `pdf/issue2470/36382471_masked-2022.pdf` 1쪽의 `Tr 2` run 은 전부
/// `w / Tf` 가 0.0200 이다 — 굴림체 `1.66/83`, HY헤드라인M `3.50/175`,
/// HY견명조 `4.34/217`. `font-weight="bold"` 만 넘기면 굵히는 양이 받는 쪽
/// 몫이라 Chromium 은 이보다 굵게 만든다(#7151).
///
/// 메트릭 DB 에 Bold 항목이 있는 face 는 배치 advance 도 Bold 메트릭으로
/// 잡았으므로 종전대로 그 face 를 요청한다. DB 에 없는 face 는 어느 쪽인지
/// 알 근거가 없어 건드리지 않는다.
pub(crate) fn faux_bold_stroke_width(style: &TextStyle, font_size: f64) -> Option<f64> {
    if !style.bold {
        return None;
    }
    let primary = style_resolver::primary_font_name(&style.font_family);
    font_metrics_data::find_metric(primary, true, style.italic)?
        .bold_fallback
        .then_some(font_size * HANCOM_FAUX_BOLD_STROKE_EM)
}

impl TextStyle {
    /// 명시한 한컴바탕 대체가 기호 전진과 잉크에 함께 적용되는 경우다. 기호 슬롯에 직접 선언한
    /// 공급자는 영문 슬롯을 굴림이 공급한다는 간접 근거(#10127)보다 앞선다.
    pub(crate) fn explicit_batang_symbol_supplier(&self) -> bool {
        self.glyph_fallback_advance_explicit
            && self.source_font_is_hft
            && !self.source_hwp3_hft_bold
            && !self.natural_program_metrics
            && !self.italic
            && self
                .original_glyph_metric_family
                .as_deref()
                .is_some_and(|face| face == "한양신명조")
            && self
                .font_family
                .split(',')
                .nth(1)
                .is_some_and(|face| face.trim().trim_matches(['\'', '"']) == "Haansoft Batang")
    }

    /// 구형 원본에서 한컴바탕으로 대체하는 보통체 한양신명조 글머리표.
    /// 조판 전진과 모든 출력 backend의 잉크가 같은 공급 계약을 소비한다.
    pub(crate) fn legacy_batang_bullet(&self) -> bool {
        // 같은 혼합 글꼴이라도 자간을 늘리지 않은 #8856의 축소 장평은
        // 원본 전각을 유지한다. 양의 자간을 함께 준 경우만 대체 폭을 쓴다.
        ((self.early_batang_bullet && self.ratio < 1.0 && self.letter_spacing > 0.0)
            || (self.legacy_hft_symbol_point
                && self.ratio == 1.0
                && self.letter_spacing == 0.0
                && self.hangul_declares_batang_substitute))
            && self.source_font_is_hft
            && !self.source_hwp3_hft_bold
            && !self.natural_program_metrics
            && !self.bold
            && !self.italic
            && !self.glyph_fallback_advance_explicit
            && !self.latin_slot_gulim_supply
            && self
                .original_glyph_metric_family
                .as_deref()
                .is_some_and(|face| face == "한양신명조")
    }

    /// 원본의 0 크기를 보존한다. 해소되지 않은 기본 스타일에만 기존 폴백을 쓴다.
    pub(crate) fn effective_font_size(&self) -> f64 {
        if let Some(size) = self.print_ink_font_size {
            return size;
        }
        if self.resolved_font_size || self.font_size > 0.0 {
            self.font_size
        } else {
            12.0
        }
    }

    /// 런을 각주·인라인 개체 경계에서 나눠도 같은 공백 구간을 이어받는다.
    pub(crate) fn for_text_fragment(&self, scalar_start: usize) -> Self {
        let mut style = self.clone();
        style.space_compression = self
            .space_compression
            .as_ref()
            .map(|plan| plan.for_fragment(scalar_start));
        style.unjustified_leading_spaces =
            self.unjustified_leading_spaces.saturating_sub(scalar_start);
        style
    }

    /// 원문 앞 조각이 소비한 저장 탭을 건너뛰고 남은 조각의 스타일을 만든다.
    pub(crate) fn for_source_text_fragment(&self, scalar_start: usize, source: &[char]) -> Self {
        let mut style = self.for_text_fragment(scalar_start);
        let prior_tabs = source
            .iter()
            .take(scalar_start)
            .filter(|c| **c == '\t')
            .count();
        style.inline_tabs = self.inline_tabs.iter().skip(prior_tabs).copied().collect();
        style
    }

    /// 위첨자/아래첨자 run 의 **그리기** 글꼴 크기와 baseline 을 계산한다.
    ///
    /// SVG·Canvas·HTML·Skia·paint JSON 이 각자 하드코딩하던 동일 상수를 한곳으로
    /// 모은 것이다 (#2771). 레이아웃 advance 는 본문 run 기준을 유지하고 실제
    /// 글리프 크기와 baseline 만 조정한다는 계약은 종전과 같다.
    ///
    /// 원본의 글자 위치는 줄 기준선에 한 번만 적용한다.
    pub fn script_draw_metrics(&self, base_font_size: f64, baseline_y: f64) -> (f64, f64) {
        self.script_metrics.draw_metrics(
            base_font_size,
            baseline_y,
            self.superscript,
            self.subscript,
            self.font_position,
        )
    }

    /// 글자폭 맞춤(fit) 대상 advance 에 적용할 배율 (#2771, #5756).
    ///
    /// SVG `textLength` 와 Canvas `fit_scale` 은 "레이아웃 advance 에 글리프 폭을
    /// 맞춘다". [#5756] 이후 첨자 run 의 **레이아웃 advance 자체**가 그리기
    /// 배율로 측정되므로(`text_measurement::style_params`), 대상 advance 는
    /// 이미 축소 글리프의 자연 폭과 일치한다 — 여기서 또 줄이면 이중 축소로
    /// 글리프가 0.49 배까지 눌린다. 항상 1.0(항등)을 돌려준다.
    pub fn script_advance_scale(&self) -> f64 {
        1.0
    }

    /// 브라우저 렌더러가 실제 glyph 폭을 맞출 때 사용할 advance 를 반환한다.
    ///
    /// `extra_char_spacing` 의 양수 값은 배분/나눔 정렬에서 다음 cluster 의 시작
    /// 위치를 옮기는 간격이다. 이를 SVG `textLength` 또는 Canvas `scaleX`의 목표
    /// 폭에 포함하면 영문·숫자 glyph 자체가 가로로 늘어난다. 문자 위치 계산은
    /// 그대로 두고, glyph 맞춤 단계에서만 이 간격을 제외한다.
    ///
    /// 음수 간격은 `glyph_fit_positions`에서 간격 전의 폭을 다시 측정한다.
    /// 그 결과를 이곳에서 다시 늘리지 않는다. 양수 간격만 여기서 제외한다.
    pub(crate) fn glyph_fit_advance(&self, layout_cluster_advance: f64) -> Option<f64> {
        if !layout_cluster_advance.is_finite() || !self.extra_char_spacing.is_finite() {
            return None;
        }
        if self.extra_char_spacing > 0.0 {
            Some((layout_cluster_advance - self.extra_char_spacing).max(0.0))
        } else {
            Some(layout_cluster_advance)
        }
    }

    /// 장평은 가로 그리기 축만 바꾸며 선언 크기와 배치 전진폭은 보존한다.
    /// 한컴 Print의 Tf·세로 CTM과 Tz를 각각 대조한 계약이다.
    /// PDF 추출기가 행렬 행렬식의 제곱근으로 보고한 크기를 세로 크기로 쓰지 않는다.
    pub fn ratio_draw_params(&self, font_size: f64) -> (f64, f64) {
        condensed_ratio_draw_params(font_size, self.ratio)
    }

    /// 공식 장평은 정수 백분율이다. 99·101%도 항등 변환으로 생략하지 않는다.
    /// 각 paint가 정밀도 변환 전에 같은 정규화 결과로 가로 변환을 선택한다.
    pub fn has_horizontal_ratio(&self) -> bool {
        self.ratio_draw_params(1.0).1 != 1.0
    }

    /// 시각적 bold 여부.
    ///
    /// CharShape.bold=true 외에도 HY헤드라인M 같은 heavy display face 를
    /// 사용할 때 true 를 반환. 해당 face 가 fallback 으로 대체될 때 발생하는
    /// 시각 bold 소실을 보완하기 위해 SVG 출력 시 font-weight="bold" 강제에
    /// 사용된다.
    pub fn is_visually_bold(&self) -> bool {
        self.bold
            || self.fallback_heavy_face
            || crate::renderer::style_resolver::is_heavy_display_face(&self.font_family)
            || crate::renderer::style_resolver::is_bold_weight_face(&self.font_family)
    }

    /// 중고딕 계열(font-weight 500) 여부. SVG/HTML 출력 시 `font-weight: 500` 힌트 삽입에 사용.
    pub fn is_medium_weight(&self) -> bool {
        !self.bold && crate::renderer::style_resolver::is_medium_weight_face(&self.font_family)
    }

    /// CSS/SVG font-weight hint for fallback rendering.
    pub fn css_font_weight(&self) -> Option<&'static str> {
        if self.is_visually_bold() {
            Some("bold")
        } else if crate::renderer::style_resolver::is_light_weight_face(&self.font_family) {
            Some("300")
        } else if self.is_medium_weight() {
            Some("500")
        } else {
            None
        }
    }
}

/// 반각 강제 구두점(`U+2018..=U+2027`, 반각 낫표)을 그릴 때의 가로 배율.
///
/// 대체 글꼴의 글리프가 전진폭보다 넓을 때만 전진폭에 맞춰 누른다. 종전에는
/// 글리프 폭과 무관하게 0.5배로 눌러, 이미 좁은 대체 글리프(곡선 따옴표 등)가
/// 실선처럼 가늘어지고 전진폭 안에 빈칸이 남았다.
pub fn halfwidth_punct_paint_scale(advance: f64, glyph_width: f64) -> f64 {
    if !(advance > 0.0 && glyph_width > 0.0) {
        return 0.5;
    }
    (advance / glyph_width).min(1.0)
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            literal_soft_hyphen: false,
            bidi_layout: None,
            emphasis_skip_first_cluster: false,
            top_underline_font_size: None,
            top_underline_phase: None,
            underline_line_descent: None,
            script_metrics: Default::default(),
            supplemental_metrics: None,
            isolated_jamo_font: None,
            shadow_offset_percent: None,
            continuous_shadow: None,
            space_compression: None,
            font_family: String::new(),
            font_size: 0.0,
            fixed_glyph_advances: false,
            hft_symbol_program: Default::default(),
            source_font_is_hft: false,
            source_font_is_ttf: false,
            source_latin_slot_differs: false,
            fallback_heavy_face: false,
            selected_primary_font_program: None,
            source_verified_hft_bold_tracking: false,
            source_hwp3_hft_bold: false,
            hanyang_fallback_ink: false,
            hangul2024_layout: false,
            modern_hft_triangle_advance: false,
            legacy_hft_symbol_point: false,
            preserve_hwp2007_hft_round_marker: false,
            h2gtrm_faux_bold_tracking: false,
            replay_hangul_bold: false,
            resolved_font_size: false,
            print_ink_font_size: None,
            font_position: None,
            hft_print_frame: false,
            print_text_device_frame: false,
            source_dc_frame: false,
            preserve_glyph_ink: false,
            natural_program_metrics: false,
            latin_decimal_halfwidth: false,
            color: 0,
            bold: false,
            italic: false,
            underline: UnderlineType::None,
            strikethrough: false,
            kerning: false,
            letter_spacing: 0.0,
            ratio: 1.0,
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
            text_paint: None,
            outline_type: 0,
            shadow_type: 0,
            shadow_color: 0x00B2B2B2,
            shadow_offset_x: 0.0,
            shadow_offset_y: 0.0,
            emboss: false,
            engrave: false,
            superscript: false,
            subscript: false,
            emphasis_dot: 0,
            underline_shape: 0,
            strike_shape: 0,
            underline_color: 0,
            strike_color: 0,
            shade_color: 0x00FFFFFF,
            font_metric_trusted: false,
            native_pua_metrics: None,
            native_otf_metrics: None,
            glyph_fallback_advance_explicit: false,
            latin_slot_gulim_supply: false,
            hangul_declares_batang_substitute: false,
            early_batang_bullet: false,
            metric_font_family: None,
            original_glyph_metric_family: None,
            font_space_em: None,
            inherited_half_space_em: false,
            layout_half_space: false,
            layout_half_space_em: None,
            regenerated_font_metrics: false,
            literal_figure_space: false,
            literal_figure_space_em: None,
            unpaired_low_surrogate: false,
            hft_hangul_face: false,
            hft_font_face: false,
            hft_fullwidth_dot: false,
            batang_substitute: Default::default(),
            ascii_punct_latin: None,
        }
    }
}

/// 패턴 채우기 정보
#[derive(Debug, Clone, Copy, Serialize)]
pub struct PatternFillInfo {
    /// HWP 무늬 종류 0~5 (`crate::model::style::HatchStyle`). 0=─, 1=│, 2=＼, 3=／, 4=＋, 5=×
    pub pattern_type: i32,
    /// 한컴 인쇄 무늬의 576HU 반복 주기를 현재 출력 DPI로 변환한 값.
    pub tile_size: f64,
    /// 무늬색
    pub pattern_color: ColorRef,
    /// 배경색
    pub background_color: ColorRef,
}

/// 도형 렌더링 스타일
#[derive(Debug, Clone, Serialize)]
pub struct ShapeStyle {
    /// 채우기 색상 (None이면 채우기 없음)
    pub fill_color: Option<ColorRef>,
    /// 패턴 채우기 (무늬 0~5일 때)
    pub pattern: Option<PatternFillInfo>,
    /// 테두리 색상
    pub stroke_color: Option<ColorRef>,
    /// 테두리 두께 (px)
    pub stroke_width: f64,
    /// 테두리 종류
    pub stroke_dash: StrokeDash,
    /// 채우기 불투명도 (0.0=완전 투명, 1.0=불투명).
    pub opacity: f64,
    /// 선 투명도 (0=불투명 ~ 255=투명). 채우기 투명도와 따로 선에만 건다.
    #[serde(skip_serializing_if = "is_opaque")]
    pub stroke_alpha: u8,
    /// 그림자 (None이면 그림자 없음)
    pub shadow: Option<ShadowStyle>,
}

fn is_opaque(alpha: &u8) -> bool {
    *alpha == 0
}

/// 선 투명도(0=불투명 ~ 255=투명)를 그리기 불투명도(1.0=불투명)로 바꾼다.
pub fn alpha_to_opacity(alpha: u8) -> f64 {
    1.0 - f64::from(alpha) / 255.0
}

/// 도형 그림자 스타일
#[derive(Debug, Clone, Serialize)]
pub struct ShadowStyle {
    /// HWP 도형 그림자 종류 (1~14, HWPX SHADOWTYPE과 대응)
    pub shadow_type: u32,
    /// 그림자 색상
    pub color: ColorRef,
    /// X 오프셋 (px)
    pub offset_x: f64,
    /// Y 오프셋 (px)
    pub offset_y: f64,
    /// 투명도 (0~255, 0=불투명)
    pub alpha: u8,
}

impl Default for ShapeStyle {
    fn default() -> Self {
        Self {
            fill_color: None,
            pattern: None,
            stroke_color: None,
            stroke_width: 0.0,
            stroke_dash: StrokeDash::default(),
            opacity: 1.0,
            stroke_alpha: 0,
            shadow: None,
        }
    }
}

/// 그라데이션 채우기 렌더링 정보
#[derive(Debug, Clone, Serialize)]
pub struct GradientFillInfo {
    /// 유형 (1: 줄무늬/선형, 2: 원형, 3: 원뿔형, 4: 사각형)
    pub gradient_type: i16,
    /// 기울임 각도 (도)
    pub angle: i16,
    /// 가로 중심 (%)
    pub center_x: i16,
    /// 세로 중심 (%)
    pub center_y: i16,
    /// 색상 목록 (ColorRef)
    ///
    /// [`expand_gradient_steps`] 가 편 **띠 단위 stop** 이다 — 모델의 색 목록과 1:1 이
    /// 아니다. `positions` 와 길이가 같고, 같은 offset 이 두 번 나오면 하드 경계다.
    pub colors: Vec<ColorRef>,
    /// 색상 위치 (0.0~1.0 정규화)
    pub positions: Vec<f64>,
}

/// 두 색 사이를 채널별로 선형 보간한다.
fn lerp_color(from: ColorRef, to: ColorRef, t: f64) -> ColorRef {
    let t = t.clamp(0.0, 1.0);
    let mut out = 0u32;
    for shift in [0, 8, 16] {
        let a = ((from >> shift) & 0xff) as f64;
        let b = ((to >> shift) & 0xff) as f64;
        // 독립 한컴 Print의 양방향 RGB 대조군은 최종값 반올림이 아니라
        // 시작색에 대한 signed 변화량의 소수부를 버린 뒤 더한다.
        // 예: 210→40의 1/6은182, 40→210의 1/6은68이다.
        let v = (a + ((b - a) * t).trunc()).clamp(0.0, 255.0) as u32;
        out |= v << shift;
    }
    out
}

/// `(colors, positions)` 가 이루는 색 램프를 `t`(0~1) 에서 표집한다.
fn sample_ramp(colors: &[ColorRef], positions: &[f64], t: f64) -> ColorRef {
    match colors.len() {
        0 => 0,
        1 => colors[0],
        n => {
            let at = |i: usize| -> f64 {
                positions
                    .get(i)
                    .copied()
                    .unwrap_or(i as f64 / (n - 1) as f64)
            };
            let t = t.clamp(0.0, 1.0);
            for i in 1..n {
                let (p0, p1) = (at(i - 1), at(i));
                if t <= p1 || i == n - 1 {
                    let span = p1 - p0;
                    let local = if span.abs() < f64::EPSILON {
                        0.0
                    } else {
                        (t - p0) / span
                    };
                    return lerp_color(colors[i - 1], colors[i], local);
                }
            }
            colors[n - 1]
        }
    }
}

/// HWP 그러데이션의 `step`(띠 개수)·`step_center`(전이 위치 %)를 렌더 stop 목록으로 편다.
///
/// [#6822] 한/글은 그러데이션 축을 **`step` 개의 띠**로 잘라 각 띠를 단색으로 칠하고,
/// 띠 경계들의 가운데를 `step_center`% 지점에 놓는다. 렌더 IR 은 이 두 값을 담지 않아
/// 전이가 언제나 50% 에 고정됐다.
///
/// 실측(`samples/issue6551/113424_evaluation_guideline.hwpx`, 한/글 2024 정본):
///
/// ```text
///   step=2  stepCenter=8   장 제목 막대  초록→흰색 하드 경계가 축의 8% 지점
///   step=50 stepCenter=50  구분 막대     균등한 50개 띠 (사실상 매끄러운 램프)
/// ```
///
/// `step <= 1` 이거나 색이 둘 미만이면 띠를 만들지 않고 원본을 그대로 돌려준다 —
/// 값이 없는 문서의 현행 동작을 바꾸지 않기 위해서다.
pub fn expand_gradient_steps(
    colors: &[ColorRef],
    positions: &[f64],
    step: i16,
    step_center: u8,
) -> (Vec<ColorRef>, Vec<f64>) {
    match try_expand_gradient_steps(
        colors,
        positions,
        step,
        step_center,
        &style_resolver::storage::Unbounded,
    ) {
        Ok(stops) => stops,
        Err(never) => match never {},
    }
}

pub(crate) fn try_expand_gradient_steps<S: style_resolver::storage::Storage>(
    colors: &[ColorRef],
    positions: &[f64],
    step: i16,
    step_center: u8,
    storage: &S,
) -> Result<(Vec<ColorRef>, Vec<f64>), S::Error> {
    let bands = step.max(0) as usize;
    if bands <= 1 || colors.len() < 2 {
        return Ok((storage.copy_slice(colors)?, storage.copy_slice(positions)?));
    }

    // 띠 경계는 균등 위치 `m` 을 두 구간 선형으로 옮겨 가운데(m=0.5)가 `c` 에 오게 한다.
    // `c == 0.5` 면 항등이므로 기본값 문서는 지금 그리는 것과 같은 균등 띠가 된다.
    let c = (step_center as f64 / 100.0).clamp(0.0, 1.0);
    let warp = |m: f64| -> f64 {
        if m <= 0.5 {
            2.0 * m * c
        } else {
            c + (m - 0.5) * 2.0 * (1.0 - c)
        }
    };

    let mut out_colors = storage.vec(bands * 2)?;
    let mut out_positions = storage.vec(bands * 2)?;
    for i in 0..bands {
        let color = sample_ramp(colors, positions, i as f64 / (bands - 1) as f64);
        let start = warp(i as f64 / bands as f64);
        let end = warp((i + 1) as f64 / bands as f64);
        out_colors.push(color);
        out_positions.push(start.clamp(0.0, 1.0));
        out_colors.push(color);
        out_positions.push(end.clamp(0.0, 1.0));
    }
    Ok((out_colors, out_positions))
}

/// [#6845] HWP 그러데이션 각도를 **사용자 좌표계**의 축 양 끝점으로 옮긴다.
///
/// 종전 두 렌더러는 각도를 상자 정규화 공간에서 다뤄 **가로세로비만큼 축이 눕는** 결함이
/// 있었다 — SVG 는 `objectBoundingBox` 백분율을 그대로 냈고, canvas 는 방향을
/// `(sin·w/2, cos·h/2)` 로 축별 배율했다. 둘 다 정사각형 상자에서만 옳다.
///
/// ## 축 방향은 `(sin a, −cos a)` 다
///
/// 한/글 2024 정본(`pdf/113424_evaluation_guideline-2024.pdf`)에서 두 각도로 확정했다.
///
/// ```text
///   angle=0    5쪽 목차 막대 `#C8EDFF → #FFFFFF`
///              정본은 아래가 `#C8EDFF`, 위가 흰색 → 축은 **위쪽**       (0, −1)
///   angle=90   29쪽 구분 막대 `#000080 → #99CCFF`  → 축은 오른쪽        (1, 0)
///   angle=110  7쪽 장 제목 막대, 등색선 기울기 dx/dy = −0.365
///              → 축 (0.939, 0.343) = (sin 110°, −cos 110°)
/// ```
///
/// SVG·canvas 는 y 가 아래로 자라므로 `cos` 의 부호를 뒤집어야 한다. 종전 코드는 `+cos`
/// 라 `angle=0` 에서 위아래가 반대였다.
///
/// ## 끝점은 상자를 덮도록 잡는다
///
/// 상자를 축 방향으로 정사영한 길이의 절반이 `(|dx|·w + |dy|·h) / 2` 이므로, 중심에서
/// 그만큼 양쪽으로 벌리면 어떤 각도에서도 상자 전체가 램프 안에 들어온다.
pub fn linear_gradient_axis(angle: i16, x: f64, y: f64, w: f64, h: f64) -> (f64, f64, f64, f64) {
    let a = ((angle % 360 + 360) % 360) as f64;
    let rad = a.to_radians();
    let (dx, dy) = (rad.sin(), -rad.cos());
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let half = (dx.abs() * w + dy.abs() * h) / 2.0;
    (
        cx - dx * half,
        cy - dy * half,
        cx + dx * half,
        cy + dy * half,
    )
}

/// 선형 그러데이션의 첫 색은 원본 중심에, 마지막 색은 양쪽 끝에 놓인다.
/// 한컴 Print의 0/50/100% 중심 대조군에서 50%는 두 방향, 끝 중심은 한 방향 램프다.
/// 중심이 치우치면 먼 쪽 끝에만 마지막 색이 놓인다.
/// step/stepCenter로 이미 편 stop의 순서·불연속도 함께 보존한다.
pub(crate) fn linear_gradient_color_stops(
    gradient: &GradientFillInfo,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> (Vec<ColorRef>, Vec<f64>) {
    let positions: Vec<_> =
        (0..gradient.colors.len())
            .map(|i| {
                gradient.positions.get(i).copied().unwrap_or_else(|| {
                    i as f64 / gradient.colors.len().saturating_sub(1).max(1) as f64
                })
            })
            .collect();
    if gradient.gradient_type != 1
        || gradient.colors.len() < 2
        || !(0..=100).contains(&gradient.center_x)
        || !(0..=100).contains(&gradient.center_y)
        || width <= 0.0
        || height <= 0.0
    {
        return (gradient.colors.clone(), positions);
    }
    let (x0, y0, x1, y1) = linear_gradient_axis(gradient.angle, x, y, width, height);
    let dx = x1 - x0;
    let dy = y1 - y0;
    let length_squared = dx * dx + dy * dy;
    if length_squared <= 0.0 {
        return (gradient.colors.clone(), positions);
    }
    let cx = x + width * f64::from(gradient.center_x) / 100.0;
    let cy = y + height * f64::from(gradient.center_y) / 100.0;
    // 유효한 0..100% 중심은 상자 안이다. 정사영의 끝자리 부동소수 오차만 정규화한다.
    let center = (((cx - x0) * dx + (cy - y0) * dy) / length_squared).clamp(0.0, 1.0);
    // 두 방향은 중심에서 먼 끝까지의 거리를 함께 램프 길이로 쓴다. 가까운 쪽은 상자 끝에서
    // 램프가 잘려 마지막 색에 이르지 못한다(한/글 2020: 상장 리츠 육성 보도자료 17쪽의 중심
    // 40% 상자 — 아래끝은 #dcdcdc, 위끝은 #e8e8e8 이고 두 방향의 px 당 변화가 같다).
    let reach = center.max(1.0 - center);
    let mut colors = Vec::with_capacity(gradient.colors.len() * 2);
    let mut stops = Vec::with_capacity(gradient.colors.len() * 2);
    for (side, direction) in [(center, -1.0), (1.0 - center, 1.0)] {
        if side <= 0.0 {
            continue;
        }
        let end = side / reach;
        let mut ramp: Vec<_> = gradient
            .colors
            .iter()
            .copied()
            .zip(positions.iter().copied())
            .filter(|&(_, position)| position <= end)
            .collect();
        if end < 1.0 {
            ramp.push((sample_ramp(&gradient.colors, &positions, end), end));
        }
        if direction < 0.0 {
            ramp.reverse();
        }
        for (color, position) in ramp {
            colors.push(color);
            stops.push((center + direction * reach * position).clamp(0.0, 1.0));
        }
    }
    (colors, stops)
}

/// 원본 중심은 공통 색상 스톱에서 반영한다. 축을 다시 뒤집지 않는다.
pub fn linear_gradient_axis_for_fill(
    grad: &GradientFillInfo,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) -> (f64, f64, f64, f64) {
    linear_gradient_axis(grad.angle, x, y, w, h)
}

/// 원형 채우기를 상자의 가장 먼 모서리까지 펼친다.
/// 상자 정규화 좌표로 원을 만들면 비정사각형 도형에서 타원으로 왜곡된다.
pub fn radial_gradient_geometry(
    grad: &GradientFillInfo,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) -> (f64, f64, f64) {
    let cx = x + w * f64::from(grad.center_x) / 100.0;
    let cy = y + h * f64::from(grad.center_y) / 100.0;
    let dx = (cx - x).abs().max((x + w - cx).abs());
    let dy = (cy - y).abs().max((y + h - cy).abs());
    (cx, cy, dx.hypot(dy))
}

/// 사각 채우기의 중심·회전축·반변 길이. 중심에서 원본 상자 네 변까지의
/// 가장 긴 거리를 회전 전의 정사각형 반변으로 쓴다. 회전 후 모서리를 덮도록
/// 반변을 다시 늘리면 원본의 색 띠 폭이 달라진다. 정사각형 밖은 마지막 색이다.
pub fn square_gradient_geometry(
    grad: &GradientFillInfo,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) -> (f64, f64, f64, f64, f64) {
    let cx = x + w * f64::from(grad.center_x) / 100.0;
    let cy = y + h * f64::from(grad.center_y) / 100.0;
    let radius = (cx - x)
        .abs()
        .max((x + w - cx).abs())
        .max((cy - y).abs())
        .max((y + h - cy).abs());
    let angle = f64::from(grad.angle).to_radians();
    (cx, cy, radius, angle.cos(), angle.sin())
}

/// 선 렌더링 스타일
#[derive(Debug, Clone, Default, Serialize)]
pub struct LineStyle {
    /// 선 색상
    pub color: ColorRef,
    /// 선 두께 (px)
    pub width: f64,
    /// 선 종류
    pub dash: StrokeDash,
    /// Explicit physical on/off lengths in scene coordinates. A native border
    /// can have metrics different from the generic shape dash preset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dash_pattern: Option<Vec<f64>>,
    /// 선 렌더링 종류 (이중선/삼중선 등)
    pub line_type: LineRenderType,
    /// 부모의 다중선 기하 또는 겹쳐 칠하는 순서를 분해한 구성 획이다.
    /// 각 획을 다시 픽셀 중심에 옮기면 공통 간격과 복합 coverage가 바뀐다.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub compound_component: bool,
    /// 원본 프레임의 분수 장치 좌표를 유지한다. 최소 획 폭과 별개이며,
    /// 용지 테두리를 표 격자처럼 화소 중심에 옮기지 않는다.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub preserve_fractional_position: bool,
    /// 시작 화살표
    pub start_arrow: ArrowStyle,
    /// 끝 화살표
    pub end_arrow: ArrowStyle,
    /// 시작 화살표 크기 (HWP bits 22-25: 0=작은-작은 ~ 8=큰-큰)
    pub start_arrow_size: u8,
    /// 끝 화살표 크기 (HWP bits 26-29)
    pub end_arrow_size: u8,
    /// 그림자
    pub shadow: Option<ShadowStyle>,
    /// 선 투명도 (0=불투명 ~ 255=투명). 화살표도 같이 옅어진다.
    #[serde(skip_serializing_if = "is_opaque")]
    pub alpha: u8,
}

/// 테두리 점선 종류
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub enum StrokeDash {
    #[default]
    Solid,
    Dash,
    Dot,
    DashDot,
    DashDotDot,
    /// HWP5 도형의 파선. 반복 구간은 선 굵기에 비례한다.
    HwpDash,
    HwpDot,
    HwpDashDot,
    HwpDashDotDot,
    HwpLongDash,
    HwpCircle,
    /// 생산 단계에서 확정한 출력 좌표의 반복 구간. 끝의 0은 미사용 구간이다.
    Explicit([f64; 6]),
}

/// 선 렌더링 종류 (이중선/삼중선)
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub enum LineRenderType {
    #[default]
    Single,
    /// 이중선 (같은 굵기)
    Double,
    /// 가는선-굵은선 이중선
    ThinThickDouble,
    /// 굵은선-가는선 이중선
    ThickThinDouble,
    /// 가는선-굵은선-가는선 삼중선
    ThinThickThinTriple,
}

/// 화살표 스타일
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub enum ArrowStyle {
    #[default]
    None,
    /// 화살 모양 (채움)
    Arrow,
    /// 오목한 화살 모양 (채움)
    ConcaveArrow,
    /// 속이 빈 다이아몬드
    OpenDiamond,
    /// 속이 빈 원
    OpenCircle,
    /// 속이 빈 사각
    OpenSquare,
    /// 속이 채운 다이아몬드
    Diamond,
    /// 속이 채운 원
    Circle,
    /// 속이 채운 사각
    Square,
    /// 선형 화살촉(SPEAR): 두 사선을 잇고 바닥은 닫지 않는다.
    OpenArrow,
}

/// 패스 커맨드 (벡터 도형용)
#[derive(Debug, Clone, Copy, Serialize)]
pub enum PathCommand {
    MoveTo(f64, f64),
    LineTo(f64, f64),
    CurveTo(f64, f64, f64, f64, f64, f64),
    /// SVG arc: (rx, ry, x_rotation, large_arc_flag, sweep_flag, x, y)
    ArcTo(f64, f64, f64, bool, bool, f64, f64),
    ClosePath,
}

/// SVG arc(endpoint parameterization)를 cubic bezier 곡선으로 변환
///
/// SVG spec: Implementation Notes - Arc Conversion
/// (x1, y1): 시작점, (x2, y2): 끝점, rx/ry: 반지름,
/// phi: x축 회전(도), large_arc/sweep: 플래그
pub fn svg_arc_to_beziers(
    x1: f64,
    y1: f64,
    rx: f64,
    ry: f64,
    phi_deg: f64,
    large_arc: bool,
    sweep: bool,
    x2: f64,
    y2: f64,
) -> Vec<PathCommand> {
    if (x1 - x2).abs() < 1e-6 && (y1 - y2).abs() < 1e-6 {
        return Vec::new();
    }
    if rx.abs() < 1e-6 || ry.abs() < 1e-6 {
        return vec![PathCommand::LineTo(x2, y2)];
    }
    svg_arc_curves(
        (x1, y1),
        (x2, y2),
        (rx.abs(), ry.abs()),
        phi_deg,
        large_arc,
        sweep,
        1e-10,
    )
}

// The endpoints must be distinct and the radii positive. Page-space callers
// retain their existing denominator cutoff. Glyph coordinates can be magnified
// by the run transform, so those callers can request the full f64 geometry.
fn svg_arc_curves(
    (x1, y1): (f64, f64),
    (x2, y2): (f64, f64),
    (mut rx, mut ry): (f64, f64),
    phi_deg: f64,
    large_arc: bool,
    sweep: bool,
    min_denominator: f64,
) -> Vec<PathCommand> {
    use std::f64::consts::PI;
    let mut result = Vec::new();
    let phi = phi_deg.to_radians();
    let cos_phi = phi.cos();
    let sin_phi = phi.sin();

    // Step 1: (x1', y1') 계산
    let dx = (x1 - x2) / 2.0;
    let dy = (y1 - y2) / 2.0;
    let x1p = cos_phi * dx + sin_phi * dy;
    let y1p = -sin_phi * dx + cos_phi * dy;

    // Step 2: 반지름 보정 (너무 작은 경우 확대)
    let x1p2 = x1p * x1p;
    let y1p2 = y1p * y1p;
    let lambda = x1p2 / (rx * rx) + y1p2 / (ry * ry);
    if lambda > 1.0 {
        let s = lambda.sqrt();
        rx *= s;
        ry *= s;
    }
    let rx2 = rx * rx;
    let ry2 = ry * ry;

    // Step 3: 중심점' (cx', cy') 계산
    let num = (rx2 * ry2 - rx2 * y1p2 - ry2 * x1p2).max(0.0);
    let den = rx2 * y1p2 + ry2 * x1p2;
    let sq = if den > min_denominator {
        (num / den).sqrt()
    } else {
        0.0
    };
    let sign = if large_arc == sweep { -1.0 } else { 1.0 };
    let cxp = sign * sq * rx * y1p / ry;
    let cyp = sign * sq * (-ry * x1p) / rx;

    // Step 4: 중심점 (cx, cy) 계산
    let cx = cos_phi * cxp - sin_phi * cyp + (x1 + x2) / 2.0;
    let cy = sin_phi * cxp + cos_phi * cyp + (y1 + y2) / 2.0;

    // Step 5: θ1 (시작 각도), dθ (호 각도) 계산
    let theta1 = ((y1p - cyp) / ry).atan2((x1p - cxp) / rx);
    let theta2 = ((-y1p - cyp) / ry).atan2((-x1p - cxp) / rx);
    let mut dtheta = theta2 - theta1;

    if !sweep && dtheta > 0.0 {
        dtheta -= 2.0 * PI;
    }
    if sweep && dtheta < 0.0 {
        dtheta += 2.0 * PI;
    }

    // 호를 최대 90° 세그먼트로 분할하여 bezier 근사
    let n_segs = (dtheta.abs() / (PI / 2.0 + 0.001)).ceil().max(1.0) as usize;
    let seg_angle = dtheta / n_segs as f64;

    for i in 0..n_segs {
        let t1 = theta1 + seg_angle * i as f64;
        let t2 = theta1 + seg_angle * (i + 1) as f64;

        // 호 세그먼트의 bezier 제어점 계산
        // alpha = 4/3 * tan(segment_angle / 4)
        let alpha = 4.0 / 3.0 * (seg_angle / 4.0).tan();

        let cos_t1 = t1.cos();
        let sin_t1 = t1.sin();
        let cos_t2 = t2.cos();
        let sin_t2 = t2.sin();

        // 단위 원 위의 제어점 (반지름 적용 전)
        let ep1x = cos_t1 - alpha * sin_t1;
        let ep1y = sin_t1 + alpha * cos_t1;
        let ep2x = cos_t2 + alpha * sin_t2;
        let ep2y = sin_t2 - alpha * cos_t2;

        // 반지름 적용
        let cp1x = rx * ep1x;
        let cp1y = ry * ep1y;
        let cp2x = rx * ep2x;
        let cp2y = ry * ep2y;
        let endx = rx * cos_t2;
        let endy = ry * sin_t2;

        // 회전(phi) + 이동(cx, cy) 적용
        result.push(PathCommand::CurveTo(
            cos_phi * cp1x - sin_phi * cp1y + cx,
            sin_phi * cp1x + cos_phi * cp1y + cy,
            cos_phi * cp2x - sin_phi * cp2y + cx,
            sin_phi * cp2x + cos_phi * cp2y + cy,
            cos_phi * endx - sin_phi * endy + cx,
            sin_phi * endx + cos_phi * endy + cy,
        ));
    }

    result
}

/// 한양 HFT 불릿과 비어 있는 대체 TTF 원 기호의 실제 원 윤곽을 보존한다.
/// 한컴 PDF Type3 /HFT8: 중심 (500,352), 가로 반지름123.75, 세로123 /1000em.
/// U+26AB는 한컴 Print의 SegoeUIEmoji: bbox (256,-431)..(2556,1869), 2048em.
/// 명시적으로 검증된 TrueType face와 다른 기호·글꼴은 원 글리프를 유지한다.
pub(crate) fn legacy_hft_bullet_geometry(
    text: &str,
    style: &TextStyle,
) -> Option<(f64, f64, f64, f64)> {
    let face = style.font_family.split(',').next().unwrap_or("").trim();
    if style.font_metric_trusted || !matches!(face, "한양신명조" | "HanyangSinMyeongJo") {
        return None;
    }
    let (cx, cy, rx, ry) = match text {
        "∙" => (0.5, -0.352, 0.12375, 0.123),
        // HBATANG의 cmap hit는 있지만 uni26AB 윤곽은 비어 있다. 글자 전진·소유는
        // 유지하고, 한컴이 선택한 실제 fallback의 원을 같은 em 좌표계로 그린다.
        "⚫" => (
            1406.0 / 2048.0,
            -719.0 / 2048.0,
            1150.0 / 2048.0,
            1150.0 / 2048.0,
        ),
        _ => return None,
    };
    let size = style.script_font_size(style.font_size);
    let ratio = if style.ratio > 0.0 { style.ratio } else { 1.0 };
    Some((size * ratio * cx, size * cy, size * ratio * rx, size * ry))
}

/// 렌더러 트레이트 (모든 백엔드가 구현)
pub trait Renderer {
    /// 페이지 렌더링 시작
    fn begin_page(&mut self, width: f64, height: f64);
    /// 페이지 렌더링 종료
    fn end_page(&mut self);

    /// 텍스트 그리기
    fn draw_text(&mut self, text: &str, x: f64, y: f64, style: &TextStyle);
    /// Layout owner가 확정한 run-relative 문자 경계값으로 텍스트를 그린다.
    ///
    /// K0와 positioned replay를 지원하지 않는 보조 renderer는 기존 `draw_text`를
    /// 그대로 쓴다. K1 visual backend만 이 메서드를 override하며 font lookup이나
    /// shaping을 다시 수행하지 않는다.
    fn draw_text_positioned(
        &mut self,
        text: &str,
        x: f64,
        y: f64,
        style: &TextStyle,
        _positions: Option<&[f64]>,
    ) {
        self.draw_text(text, x, y, style);
    }
    /// 사각형 그리기 (corner_radius > 0이면 둥근 모서리)
    fn draw_rect(&mut self, x: f64, y: f64, w: f64, h: f64, corner_radius: f64, style: &ShapeStyle);
    /// 선 그리기
    fn draw_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, style: &LineStyle);
    /// 타원 그리기
    fn draw_ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, style: &ShapeStyle);
    /// 이미지 그리기
    fn draw_image(&mut self, data: &[u8], x: f64, y: f64, w: f64, h: f64);
    /// 패스 그리기 (벡터 도형)
    fn draw_path(&mut self, commands: &[PathCommand], style: &ShapeStyle);
}

/// HWPUNIT → 픽셀 변환 (96 DPI 기준)
pub const DEFAULT_DPI: f64 = 96.0;
pub const HWPUNIT_PER_INCH: f64 = 7200.0;

/// [#8481] 한/글이 저장한 「짧은 줄 상자」인가.
///
/// 여러 줄 문단의 마지막 줄이 아닌 줄을 한/글이 `line_height = 글자 크기 × 0.6`,
/// `baseline_distance = 글자 크기 × 0.8`, `line_spacing = line_height × (줄간격% − 100)` 으로
/// 저장한 문서가 있다(마지막 줄만 `line_height = 글자 크기`). 저장 사다리(`vertical_pos`)도 그
/// 값으로 전진하고, 한/글은 그 줄 상자대로 인쇄한다. 이 줄을 글자 크기로 다시 키우면 줄
/// 전진이 한/글의 1.67배가 되어 칸 밖으로 넘친다.
///
/// 정본: `samples/issue8481/1051000-201000050_mode4_final_report.hwp` 258쪽(구역 1 문단 2250
/// 칸 57: 10pt 글자, 저장 줄 600/480 → 1000/800, vpos 0 → 1080, 한/글 2024 Print 줄 전진
/// 14.4px), `samples/issue8842/1351000-201800239_hpv_cohort_final_report.hwp` 111·112쪽(9pt 글자,
/// 저장 줄 540/324). 값이 0.6배가 아닌 작은 줄높이(합성 줄, 400HU 자리표시 등)는 대상이 아니다.
#[inline]
pub(crate) fn stored_short_line_box(raw_lh: f64, max_fs: f64) -> bool {
    raw_lh > 0.0 && max_fs > 0.0 && (raw_lh - max_fs * 0.6).abs() <= 0.02
}

/// LINE_SEG line_height가 줄의 최대 글자 크기보다 작으면
/// ParaShape의 줄간격 설정으로 재계산한다.
/// height_measurer와 layout 양쪽에서 동일 로직을 사용해야 한다.
#[inline]
pub fn corrected_line_height(
    raw_lh: f64,
    max_fs: f64,
    ls_type: LineSpacingType,
    ls_val: f64,
) -> f64 {
    if max_fs > 0.0 && raw_lh < max_fs && !stored_short_line_box(raw_lh, max_fs) {
        match ls_type {
            LineSpacingType::Percent => max_fs * ls_val / 100.0,
            LineSpacingType::Fixed => ls_val.max(max_fs),
            LineSpacingType::SpaceOnly => max_fs + ls_val,
            LineSpacingType::Minimum => ls_val.max(max_fs),
        }
    } else {
        raw_lh
    }
}

/// LINE_SEG의 line_height/line_spacing 의미를 보존하면서 폴백 line_height를 보정한다.
///
/// raw line_height가 글자 크기보다 작은 합성 줄은 한컴의
/// `(line_height=base, line_spacing=extra)` 모델에 맞춰 분해한다.
#[inline]
pub fn corrected_line_metrics(
    raw_lh: f64,
    raw_ls: f64,
    max_fs: f64,
    ls_type: LineSpacingType,
    ls_val: f64,
) -> (f64, f64) {
    if max_fs > 0.0 && raw_lh < max_fs && !stored_short_line_box(raw_lh, max_fs) {
        match ls_type {
            LineSpacingType::Percent => {
                // [#2279] sub-100% 퍼센트 음수 gap 존중 (line_breaking 정합)
                // 0% 는 실값이다 — line_breaking 과 같은 계약(>=)으로 맞춘다.
                let extra = if ls_val >= 0.0 {
                    max_fs * (ls_val - 100.0) / 100.0
                } else {
                    0.0
                };
                (max_fs, extra)
            }
            LineSpacingType::Fixed => (ls_val.max(max_fs), 0.0),
            LineSpacingType::SpaceOnly => (max_fs, ls_val.max(0.0)),
            LineSpacingType::Minimum => (ls_val.max(max_fs), 0.0),
        }
    } else {
        (raw_lh, raw_ls)
    }
}

/// 구역 첫 문단의 저장 줄 metrics를 재조판할 수 있는 구조인가.
///
/// `SectionDef`와 `ColumnDef`가 함께 들어 있는 문단은 본문 첫 줄을 선언하는
/// HWPX 구조다. task2093처럼 해당 첫 줄의 저장 좌표계 전체가 오래된 경우에만
/// 줄 높이와 baseline을 글꼴 기준으로 다시 계산한다. 일반 본문/미주 문단의 큰
/// 줄 높이는 의도된 조판일 수 있으므로 이 보정 대상이 아니다.
#[inline]
pub(crate) fn controls_mark_section_start(controls: &[Control]) -> bool {
    let mut has_section_def = false;
    let mut has_column_def = false;

    for control in controls {
        match control {
            Control::SectionDef(_) => has_section_def = true,
            Control::ColumnDef(_) => has_column_def = true,
            Control::Bookmark(_) => {}
            _ => return false,
        }
    }

    has_section_def && has_column_def
}

const STALE_SOURCE_LINE_ADVANCE_MULTIPLIER: f64 = 40.0;

/// 조합 줄의 최대 글꼴 크기를 구한다.
///
/// 문단 선두의 구역/단 정의처럼 가시 문자가 아닌 control이 UTF-16 stream offset을
/// 앞당기면, 조합 과정에서 줄 run의 글자 모양을 해소하지 못하는 문서가 있다. 이때도
/// 해당 줄 시작 위치의 `CharShapeRef`는 원본 문단에 남아 있으므로 이를 보조 근거로
/// 사용한다. run에서 얻은 유효한 크기가 있으면 그것을 항상 우선한다.
pub(crate) fn composed_line_max_font_size(
    line: &composer::ComposedLine,
    para: &crate::model::paragraph::Paragraph,
    styles: &style_resolver::ResolvedStyleSet,
) -> f64 {
    let run_max = line
        .runs
        .iter()
        .filter(|run| composed_run_reserves_font_height(run))
        .filter_map(|run| {
            styles
                .char_styles
                .get(run.char_style_id as usize)
                .map(|style| style.font_size)
        })
        .fold(0.0f64, f64::max);

    let reference_max = composed_line_reference_font_size(line, para, styles);
    let run_max = run_max.max(reference_max);
    if run_max > 0.0 {
        return run_max;
    }

    // 개체 마커만 있는 줄은 개체/저장 줄 상자가 높이를 소유한다.
    // 빈 문단의 글꼴 폴백과 달리 U+FFFC 자체의 글자 크기를 예약하지 않는다.
    if !line.runs.is_empty()
        && line
            .runs
            .iter()
            .all(|run| !composed_run_reserves_font_height(run))
    {
        return 0.0;
    }

    para.char_shape_id_at(line.char_start)
        .or_else(|| para.char_shapes.first().map(|shape| shape.char_shape_id))
        .and_then(|shape_id| styles.char_styles.get(shape_id as usize))
        .map(|style| style.font_size)
        .unwrap_or(0.0)
}

/// 참조 번호의 명목 글자 크기도 소유 줄의 상자에 참여한다. 표시 글리프가
/// 3/4 크기여도 그 제어 슬롯의 저장 글자모양을 본문 문자 모양으로 대체하지 않는다.
pub(crate) fn composed_line_reference_font_size(
    line: &composer::ComposedLine,
    para: &crate::model::paragraph::Paragraph,
    styles: &style_resolver::ResolvedStyleSet,
) -> f64 {
    let end = line.char_start
        + line
            .runs
            .iter()
            .map(|run| run.text.chars().count())
            .sum::<usize>();
    let paragraph_end = para.text.chars().count();
    let positions = para.control_text_positions();
    let raw_positions = para.control_utf16_positions();
    para.controls
        .iter()
        .enumerate()
        .filter_map(|(index, control)| {
            if !matches!(
                control,
                crate::model::control::Control::Footnote(_)
                    | crate::model::control::Control::Endnote(_)
            ) {
                return None;
            }
            let position = *positions.get(index)?;
            if position < line.char_start
                || (position >= end && !(position == end && end == paragraph_end))
            {
                return None;
            }
            let raw = raw_positions.get(index)?;
            let shape = para
                .char_shapes
                .iter()
                .rev()
                .find(|shape| shape.start_pos <= *raw)?;
            styles
                .char_styles
                .get(shape.char_shape_id as usize)
                .map(|style| style.font_size)
        })
        .fold(0.0_f64, f64::max)
}

/// 외곽선과 같은 채움 상자는 후행 줄간격을 감싼다. 측정·마지막 흐름 경계와
/// 실제 paragraph border painter가 같은 점유 조건을 소비한다.
pub(crate) fn paragraph_outline_reserves_line_spacing(
    border_fill_id: u16,
    styles: &style_resolver::ResolvedStyleSet,
) -> bool {
    border_fill_id
        .checked_sub(1)
        .and_then(|index| styles.border_styles.get(usize::from(index)))
        .is_some_and(|style| {
            style.borders.iter().any(|border| {
                !matches!(border.line_type, crate::model::style::BorderLineType::None)
            })
        })
}

/// 공백도 글꼴 줄 상자를 가지지만 개체 대체 문자와 제어 문자에는 가시 글꼴이 없다.
pub(crate) fn composed_run_reserves_font_height(run: &composer::ComposedTextRun) -> bool {
    run.text.chars().any(|c| c != '\u{FFFC}' && !c.is_control())
}

/// 유효 저장 빈 문단 하나만 가진 각주는 본문 없는 인라인 참조다.
/// 공백·개체·명시 번호와 무효/합성 줄은 기존 각주 본문 계약으로 남긴다.
pub(crate) fn stored_footnote_is_bodyless(footnote: &crate::model::footnote::Footnote) -> bool {
    let [paragraph] = footnote.paragraphs.as_slice() else {
        return false;
    };
    let [line] = paragraph.line_segs.as_slice() else {
        return false;
    };
    paragraph.text.is_empty()
        && paragraph.controls.is_empty()
        && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && line.vertical_pos == 0
        && line.line_height > 0
        && line.segment_width > 0
}

/// 순수 텍스트 줄의 저장 metrics가 글자와 문단 스타일로부터 가능한 줄 advance보다
/// 현저히 크면 한컴처럼 재조판한다. 개체가 없는 줄에서 `line_height`와
/// `text_height`가 모두 비정상적으로 큰 값이면 저장 조판 정보가 현재 텍스트와 맞지
/// 않는다. 원본 IR은 보존하고 렌더/조판용 metrics만 바꾼다.
///
/// 40배는 10pt/160% 줄이 A4 본문 한 쪽에 가까운 높이를 단일 줄에 기록한 경우만
/// 잡는다. 이보다 작은 큰 줄은 하단 고정 틀의 fit 경계처럼 의도된 저장 조판일 수 있다.
#[inline]
pub(crate) fn source_line_metrics_need_reflow(
    raw_lh: f64,
    raw_text_height: f64,
    max_fs: f64,
    ls_type: LineSpacingType,
    ls_val: f64,
    source_metrics_reflow_eligible: bool,
) -> bool {
    if !source_metrics_reflow_eligible || max_fs <= 0.0 || raw_lh <= 0.0 || raw_text_height <= 0.0 {
        return false;
    }

    let (expected_lh, expected_ls) = corrected_line_metrics(0.0, 0.0, max_fs, ls_type, ls_val);
    let expected_advance = (expected_lh + expected_ls).max(max_fs);

    raw_lh > expected_advance * STALE_SOURCE_LINE_ADVANCE_MULTIPLIER
        && raw_text_height > expected_advance * STALE_SOURCE_LINE_ADVANCE_MULTIPLIER
}

/// 저장된 다음 줄 좌표를 현재 줄의 흐름 높이로 쓸 수 있으면 그 콘텐츠 높이를 반환한다.
///
/// `LINE_SEG.line_height`는 그림·표를 덮는 상자일 수 있지만, 한/글의 다음 줄 위치는
/// 저장 사다리(`next.vertical_pos - current.vertical_pos`)가 정한다. 다만 재조판된
/// 상자, 역행·동일 좌표, 글자 또는 글자처럼 취급되는 개체보다 작은 advance에는 저장
/// 좌표를 섞지 않는다. layout과 fallback measurement가 이 판별자를 공유한다.
#[inline]
pub(crate) fn stored_line_flow_height(
    current: &LineSeg,
    next: &LineSeg,
    rendered_line_height: f64,
    line_spacing: f64,
    flow_floor: f64,
    dpi: f64,
    source_metrics_reflowed: bool,
) -> Option<f64> {
    if source_metrics_reflowed
        || (hwpunit_to_px(current.line_height, dpi) - rendered_line_height).abs() >= 0.5
        || current.vertical_pos < 0
        || next.vertical_pos <= current.vertical_pos
    {
        return None;
    }

    let step = hwpunit_to_px(next.vertical_pos - current.vertical_pos, dpi) - line_spacing;
    (step > 0.0 && step < rendered_line_height && (flow_floor <= 0.0 || step + 0.5 >= flow_floor))
        .then_some(step)
}

/// 장평은 가로 축에 적용하고 원본 글자 크기의 세로 축은 보존한다.
/// PDF 추출 span의 size는 가로 변환까지 포함하므로 실제 Tf·CTM과 구분한다.
/// 독립 Print의 원시 연산은 세로 크기를 유지하고 Tz로 장평을 적용한다.
#[inline]
pub(crate) fn condensed_ratio_draw_params(font_size: f64, ratio: f64) -> (f64, f64) {
    (font_size, if ratio > 0.0 { ratio } else { 1.0 })
}

/// 저장 줄 metrics를 재조판하는 경우의 baseline을 글꼴 기준으로 복원한다.
///
/// 원본 `baseline_distance`도 손상된 `line_height` 좌표계에 기록되므로, 줄 높이만
/// 낮추고 baseline을 그대로 두면 SVG/Canvas 텍스트가 페이지 하단으로 이탈한다.
#[inline]
pub(crate) fn corrected_line_baseline_for_source(
    raw_baseline: f64,
    max_fs: f64,
    source_metrics_reflowed: bool,
) -> f64 {
    if source_metrics_reflowed {
        max_fs * 0.85
    } else {
        raw_baseline
    }
}

/// 문단의 단일 저장 줄이 현재 글꼴/문단 스타일 기준으로 재조판 대상인지 판별한다.
///
/// 이 판정은 HWPX의 손상된 첫 줄이 이후 문단의 `vertical_pos`까지 크게 밀어 둔
/// 경우에만 사용한다. 원본 줄 배열은 바꾸지 않고, 페이지네이터와 렌더러가 같은
/// 조판 커서 보정 여부를 결정하는 데 쓴다.
pub(crate) fn paragraph_source_line_metrics_need_reflow(
    para: &crate::model::paragraph::Paragraph,
    styles: &style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> bool {
    if !controls_mark_section_start(&para.controls)
        || !para
            .text
            .chars()
            .any(|ch| ch > '\u{001F}' && ch != '\u{FFFC}')
    {
        return false;
    }

    let [line] = para.line_segs.as_slice() else {
        return false;
    };
    let max_fs = para
        .char_shape_id_at(0)
        .or_else(|| para.char_shapes.first().map(|shape| shape.char_shape_id))
        .and_then(|shape_id| styles.char_styles.get(shape_id as usize))
        .map(|style| style.font_size)
        .unwrap_or(0.0);
    let (ls_type, ls_val) = styles
        .para_styles
        .get(para.para_shape_id as usize)
        .map(|style| (style.line_spacing_type, style.line_spacing))
        .unwrap_or((LineSpacingType::Percent, 160.0));

    source_line_metrics_need_reflow(
        hwpunit_to_px(line.line_height, dpi),
        hwpunit_to_px(line.text_height, dpi),
        max_fs,
        ls_type,
        ls_val,
        true,
    )
}

/// 구역의 저장 LINE_SEG 사다리가 "통짜 합성값"인지 판정한다 (#5854).
///
/// 한컴이 실제로 조판한 문서의 LINE_SEG 는 줄마다 그 줄의 글자 크기·줄간격을
/// 담고, 여러 줄로 접힌 문단은 줄 수만큼 세그먼트를 갖는다. 반면 일부 생성기는
/// 그 자리에 **문단 하나당 세그먼트 하나 · 전 문단 동일 튜플 · `vertical_pos` 는
/// 그 튜플의 advance 만큼 일정하게 증가**하는 사다리를 채워 넣는다. 그런 사다리는
/// 문서의 실제 글자 크기와 무관한 상수라서 조판 근거가 될 수 없다.
///
/// 실측 (`samples/hwpx/hwpx-02.hwpx`): 122 문단 전부
/// `vertsize=1000 textheight=1000 baseline=850 spacing=600`,
/// `vertpos` 는 처음부터 끝까지 정확히 1600 씩 증가한다. 그런데 문단들의 실제
/// 글자 크기는 2pt~15pt 로 갈려 82 문단이 저장 `vertsize`(10pt) 와 어긋난다.
///
/// 판정이 참이면 호출자는 (1) 줄 metrics 를 저장값이 아니라 글꼴·문단 스타일에서
/// 다시 뽑고, (2) `vertical_pos` 앵커 스냅을 끈다. 원본 IR 은 건드리지 않는다.
pub(crate) use stored_line_ladder::stored_line_ladder_is_uniform_filler;

/// [#10019] 저장 줄의 전진이 같은 문단 다음 저장 줄의 vpos 로 입증되는가.
///
/// 글자 크기보다 작은 `line_height` 는 LINE_SEG 가 없는 합성 줄의 서명이라 스타일로
/// 다시 뽑는다. 그러나 한/글이 저장한 줄이고 다음 줄이 정확히 `vpos + lh + ls` 에
/// 놓였다면 그 줄 상자는 한/글 자신의 배치 기록이다(issue-docs #243 pi=250: 첫 줄
/// lh 780·ls 548, 다음 줄 vpos 차 1328 — 한컴 2024 Print 의 줄 간격도 같다).
///
/// `composed_line_height` 는 지금 재는 조합 줄의 높이(HU)다. 저장 줄이 입증하는 것은 그 줄 상자뿐이므로
/// 조합이 높이를 바꾼 줄에는 쓰지 않는다. 전폭 표가 혼자 차지한 줄에서 내려온 글줄은 높이를 다시 뽑으라는
/// 자리표시(400HU)를 갖는데, 이것을 입증된 줄로 읽으면 다음 줄이 글자 높이보다 좁게 붙는다.
pub(crate) fn stored_line_advance_attested(
    para: &crate::model::paragraph::Paragraph,
    line_idx: usize,
    composed_line_height: i32,
) -> bool {
    use crate::model::paragraph::LineSeg;
    if para.stored_text_partition_is_dirty() || para.cell_format_vpos_dirty {
        return false;
    }
    let (Some(line), Some(next)) = (
        para.line_segs.get(line_idx),
        para.line_segs.get(line_idx + 1),
    ) else {
        return false;
    };
    let stored = |seg: &LineSeg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0;
    stored(line)
        && stored(next)
        && line.line_height == composed_line_height
        && line.line_height > 0
        && line.line_spacing >= 0
        && next.text_start > line.text_start
        && (i64::from(next.vertical_pos)
            == i64::from(line.vertical_pos)
                + i64::from(line.line_height)
                + i64::from(line.line_spacing)
            || stored_overlapped_line_box_hu(para, line_idx).is_some())
}

/// 다음 저장 줄이 이 줄의 `lh + ls`보다 앞에서 시작하면, 줄 상자는 그 전진에서 줄간격을
/// 뺀 높이다.
///
/// 한/글은 좁은 줄간격 문단의 줄 상자를 글자 크기보다 작게 적는다(같은 문단 모양의 이웃
/// 칸: lh 570·ls 340, 다음 줄 vpos 910). 같은 전진(910)을 적고도 `lh`만 글자 크기(950)로
/// 남은 줄이 있다 — 1490000-200800034 51쪽 "기타 서비스" 칸. 한/글 2020 Print의 그 행은
/// 저장 vpos 대로 2142HU(910 + 950 + 안 여백 282)이고, `lh + ls`(1290)로 쌓은 2522HU가
/// 아니다. 다음 줄의 저장 원점이 입증하는 상자를 쓴다. 글자처럼 취급 개체·수식이 있는
/// 문단의 줄은 개체가 높이를 소유하므로 다루지 않는다.
pub(crate) fn stored_overlapped_line_box_hu(
    para: &crate::model::paragraph::Paragraph,
    line_idx: usize,
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    // 개체를 품은 줄은 개체 높이가 줄 상자를 정한다. 글자만 있는 문단에만 적용한다.
    if !para.controls.is_empty()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
    {
        return None;
    }
    let line = para.line_segs.get(line_idx)?;
    let next = para.line_segs.get(line_idx + 1)?;
    let stored = |seg: &LineSeg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0;
    let advance = i64::from(next.vertical_pos) - i64::from(line.vertical_pos);
    let spacing = i64::from(line.line_spacing);
    (stored(line)
        && stored(next)
        && line.line_height > 0
        && line.line_spacing >= 0
        && next.text_start > line.text_start
        && next.column_start == line.column_start
        && next.segment_width == line.segment_width
        && advance > spacing
        && advance < i64::from(line.line_height) + spacing)
        .then(|| (advance - spacing) as i32)
}

/// 저장된 순수 텍스트 줄은 `vertsize`에 내부 여백이 포함되어도 한컴의 줄 진행이
/// `textheight + spacing`에 맞춰지는 사례가 있다. IR 값은 보존하고 렌더/조판용
/// line height만 낮춘다.
#[inline]
pub fn corrected_line_metrics_for_source(
    raw_lh: f64,
    raw_text_height: f64,
    raw_ls: f64,
    max_fs: f64,
    ls_type: LineSpacingType,
    ls_val: f64,
    use_stored_text_height: bool,
    source_metrics_reflow_eligible: bool,
) -> (f64, f64) {
    if source_line_metrics_need_reflow(
        raw_lh,
        raw_text_height,
        max_fs,
        ls_type,
        ls_val,
        source_metrics_reflow_eligible,
    ) {
        return corrected_line_metrics(0.0, 0.0, max_fs, ls_type, ls_val);
    }

    let (lh, ls) = corrected_line_metrics(raw_lh, raw_ls, max_fs, ls_type, ls_val);
    if use_stored_text_height
        && raw_text_height > 0.0
        && raw_text_height < lh
        && (max_fs <= 0.0 || raw_text_height + 0.5 >= max_fs * 0.8)
    {
        (raw_text_height, ls)
    } else {
        (lh, ls)
    }
}

/// HWP3-origin HWP5 conversions may omit PARA_LINE_SEG for body paragraphs.
/// The composer then emits synthetic lines with a tiny raw line height. For
/// those synthetic lines, applying ParaShape's percent line spacing again makes
/// the paragraph too tall compared with Hancom's converted layout.
#[inline]
pub fn corrected_line_height_for_variant_synthetic(
    raw_lh: f64,
    max_fs: f64,
    ls_type: LineSpacingType,
    ls_val: f64,
    hwp3_variant_synthetic: bool,
) -> f64 {
    if hwp3_variant_synthetic && max_fs > 0.0 && raw_lh < max_fs {
        max_fs
    } else {
        corrected_line_height(raw_lh, max_fs, ls_type, ls_val)
    }
}

/// 해소된 문단 앞 간격을 측정·배치·편집 호출에 그대로 전달한다.
///
/// HWP5 원시 간격을 parser에서 반감한 뒤 배치만 다시 두 배로 늘리던
/// 보정은 제거했다. 계보와 관계없이 공통 style resolver의 물리 값을 한 번 소비한다.
/// 기존 내부 호출의 인자 형태는 유지하지만 추가 스케일은 적용하지 않는다.
#[inline]
pub(crate) fn hwp3_variant_flow_spacing_before(base: f64, _is_hwp3_variant: bool) -> f64 {
    base
}

/// [#6630] 셀 첫 문단의 위 여백(px) — 저장 첫 줄 `LINE_SEG.vertical_pos` 를 상한으로 둔 값.
///
/// 한/글은 셀 맨 위 문단의 "문단 위 여백"을 저장 vpos 만큼 둔다 (exam_eng 바탕쪽 머리 표:
/// 위 여백 1136HU 인데 vpos=568HU=7.57px, 그림이 그만큼 아래·셀 내용 높이도 그만큼 큼).
/// 본문 column-top 문단의 증거 기반 클램프(#853·#1811)와 같은 규칙을 셀 첫 문단에 쓴다.
/// 내용 높이 측정(`calc_para_lines_height`·`height_measurer`)과 셀 배치가 같은 값을 써야
/// 세로 정렬이 어긋나지 않는다. 저장 줄이 없거나 vpos ≤ 0 이면 0 (종전과 같다).
pub(crate) fn cell_first_para_stored_lead(
    para: &crate::model::paragraph::Paragraph,
    spacing_before_px: f64,
    dpi: f64,
) -> f64 {
    if spacing_before_px <= 0.0 || zero_width_line_hosts_topbottom_table(para) {
        return 0.0;
    }
    let vpos = para
        .line_segs
        .first()
        .map(|ls| hwpunit_to_px(ls.vertical_pos, dpi))
        .unwrap_or(0.0);
    if vpos <= 0.0 {
        return 0.0;
    }
    spacing_before_px.min(vpos)
}

/// 자리차지 표 하나만 실은 문단의 앵커 줄이 폭 0 으로 저장됐는가.
///
/// 줄이 놓일 자리가 없으므로 그 문단은 글줄 없이 표만 연다. 표의 세로 오프셋은 앞 간격을
/// 더하기 전 문단 위끝에서 재며, 저장 줄의 `vertical_pos`(앞 간격)는 표를 밀지 않는다.
/// 한컴 인쇄: 앞 간격 200·표 3206HU 칸은 선언 높이 3541 그대로이고, 오프셋 131 인 칸은
/// 131 + 3206 + 안 여백 282 = 3619HU 로 선언 높이와 같다.
pub(crate) fn zero_width_line_hosts_topbottom_table(
    para: &crate::model::paragraph::Paragraph,
) -> bool {
    use crate::model::{control::Control, paragraph::LineSeg, shape::VertAlign};
    let ([Control::Table(table)], [line]) = (para.controls.as_slice(), para.line_segs.as_slice())
    else {
        return false;
    };
    para.text.is_empty()
        && line.segment_width == 0
        && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && float_placement::is_para_topbottom_float(&table.common)
        && matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
}

/// 셀 안의 단일 단 정의는 글자·개체를 그리거나 세로 흐름을 전진하지 않는다.
/// 원본 셀의 단 정의와 필드/링크 표식은 본문 글줄에 별도 상자를 추가하지 않는다.
/// 필드 결과는 문단 텍스트가 소유하며, 원본 제어 주소는 그대로 보존한다.
/// 여러 단 정의와 실제 개체 컨트롤은 일반 텍스트 글줄로 재분류하지 않는다.
pub(crate) fn cell_control_is_text_metadata(control: &crate::model::control::Control) -> bool {
    match control {
        crate::model::control::Control::ColumnDef(columns) => columns.column_count == 1,
        crate::model::control::Control::Field(_) | crate::model::control::Control::Hyperlink(_) => {
            composer::control_is_width_neutral_marker(control)
        }
        _ => false,
    }
}

pub(crate) fn cell_paragraph_has_only_text_metadata(
    para: &crate::model::paragraph::Paragraph,
) -> bool {
    para.controls.iter().all(cell_control_is_text_metadata)
}

/// 저장 줄 상자가 높이를 이미 품는 칸 안 컨트롤인가.
///
/// 텍스트 메타데이터, 글자 겹침(`tcps`, HWP 표 152), 글자처럼 취급하는 개체·수식이다.
/// 글자 겹침은 본문 글자 한 칸을 차지하는 인라인 글자이고, 글자처럼 취급하는 개체는
/// 저장 LINE_SEG 의 줄 높이가 개체 높이를 싣는다. 둘 다 별도 개체 프레임이나 흐름
/// 밀어내기를 만들지 않는다. 자리차지·어울림 개체는 줄 사다리 밖의 상자를 가진다.
pub(crate) fn cell_control_is_line_box_owned(control: &crate::model::control::Control) -> bool {
    use crate::model::control::Control;
    match control {
        Control::Table(table) => table.common.treat_as_char,
        Control::Picture(picture) => picture.common.treat_as_char,
        Control::Shape(shape) => shape.common().treat_as_char,
        Control::Equation(equation) => equation.common.treat_as_char,
        Control::CharOverlap(_) => true,
        other => cell_control_is_text_metadata(other),
    }
}

/// 저장 줄 프레임을 그대로 소유하는 셀 문단인가.
///
/// 폭이 0 인 표식만 가리는 [`cell_paragraph_has_only_text_metadata`] 와 달리 폭 계산에는
/// 쓰지 않는다.
pub(crate) fn cell_paragraph_keeps_stored_line_frame(
    para: &crate::model::paragraph::Paragraph,
) -> bool {
    para.controls.iter().all(|control| {
        cell_control_is_text_metadata(control)
            || matches!(control, crate::model::control::Control::CharOverlap(_))
    })
}

/// 저장 줄 상자가 모든 컨트롤의 높이를 품는 셀 문단인가.
pub(crate) fn cell_paragraph_is_line_box_owned(para: &crate::model::paragraph::Paragraph) -> bool {
    para.controls.iter().all(cell_control_is_line_box_owned)
}

/// 저장 줄 없는 칸 문단이 글 없이 자리차지 표만 가지면, 표의 문단 기준 원점은 앞 간격을
/// 지나기 전의 문단 위끝이다. 앞 간격은 줄을 내릴 뿐이고 그 띠는 표가 이미 차지하므로
/// 흐름에 따로 더하지 않는다(공연법 규제영향분석서 4쪽 칸 문단 4: 앞 간격 13.3px,
/// 한/글 2020 인쇄의 표는 앞 줄의 흐름 끝에서 바로 시작한다).
fn reflowed_block_table_starts_at_paragraph_top(para: &crate::model::paragraph::Paragraph) -> bool {
    use crate::model::control::Control;
    para.text.is_empty()
        && para_has_no_stored_line_segs(para)
        && para
            .controls
            .iter()
            .any(|control| matches!(control, Control::Table(_)))
        && para.controls.iter().all(|control| match control {
            Control::Table(table) => {
                float_placement::is_para_topbottom_float(&table.common)
                    && table.common.flow_with_text
                    && table.common.vert_align == crate::model::shape::VertAlign::Top
                    && table.common.vertical_offset as i32 >= 0
            }
            other => composer::control_is_width_neutral_marker(other),
        })
}

/// Stored cell starts already express their lead in the saved frame. Reflow
/// starts have no such frame and own the paragraph's declared before-space.
/// Later paragraphs own that space in both paths.
pub(crate) fn cell_paragraph_spacing_before(
    para: &crate::model::paragraph::Paragraph,
    para_index: usize,
    spacing_before: f64,
) -> f64 {
    if reflowed_block_table_starts_at_paragraph_top(para) {
        0.0
    } else if para_index > 0 || para_has_no_stored_line_segs(para) {
        spacing_before
    } else {
        0.0
    }
}

/// [#2169] 저장 LINE_SEG 부재 판별 — 원본 NO_LS 와 자기-export HWPX 재파싱본
/// (전부 synthetic, tag 0x8000_0000)을 동일 취급해 왕복 시멘틱을 정합한다
/// (#1770 계열: 국소 문맥 판별).
#[inline]
pub(crate) fn para_has_no_stored_line_segs(p: &crate::model::paragraph::Paragraph) -> bool {
    p.line_segs.is_empty() || p.line_segs.iter().all(|s| s.tag & 0x8000_0000 != 0)
}

/// 공백뿐이어도 강제 줄바꿈은 앞뒤 줄 상자를 만든다. 이때는 빈 문단의
/// 한 줄 대체 메트릭으로 덮어쓰지 않고 재조판한 줄별 메트릭을 유지한다.
pub(crate) fn is_single_blank_line_text(text: &str) -> bool {
    text.trim().is_empty() && !text.contains('\n')
}

/// [#8810] 저장 줄 없는 **글** 문단 — 저장 뒤 글을 고치고 줄 정보를 지운 문단이다.
///
/// 같은 사다리의 뒤 저장 vpos 와 되감김은 이 문단의 저장 당시 높이로 정해졌으므로, 이
/// 문단을 지난 저장 좌표는 현재 글의 조판이 아니다. 개체를 가진 문단은 본문 규칙
/// (`stored_page_boundary_invalidated_by_reflow`)과 같이 독립 소유자로 본다 — 쪽을 넘는
/// TAC 표 host 는 저장 줄 없이도 정상 저장본이다.
pub(crate) fn para_is_unstored_text(p: &crate::model::paragraph::Paragraph) -> bool {
    p.controls.is_empty() && !p.text.trim().is_empty() && para_has_no_stored_line_segs(p)
}

/// [#8507] 글자 없는 host(텍스트 스트림이 비어 있는 문단)의 개체 줄을 rhwp 가 여러 줄로 재조판했는지.
///
/// 줄 재조판은 필드 시작 뒤 줄 폭에 들지 않는 글자처럼 취급 개체를 다음 줄로 넘기고 필드
/// 줄을 빈 줄로 남긴다(한/글 2020 합성 field_over19). 이 줄들은 저장 사다리가 아니라 한 번
/// 정한 줄 구성이라, 조판과 배치가 개체를 자기 줄(`control_line_seg_index`)에 두고 앞 줄을
/// 문단 높이에 센다. 저장 줄은 각자의 저장 계약을 따른다.
pub(crate) fn para_has_composed_object_rows(p: &crate::model::paragraph::Paragraph) -> bool {
    p.text.is_empty() && p.line_segs.len() >= 2 && para_has_no_stored_line_segs(p)
}

/// 본문 글자가 없는 표 host 문단에서 표 줄(`table_line`) 뒤의 저장 줄들이 차지하는 높이(HU).
///
/// 쪽 번호 감추기 같은 컨트롤만 남은 줄도 한/글은 줄 상자(높이+간격)를 쌓는다.
/// 본문 줄이 없어 post-text 로 나가지 않으므로 조판과 그리기가 이 값을 함께 더한다.
/// 한/글이 계산한 저장 줄이 같은 쪽에서 끊김 없이 이어질 때만 값을 돌려준다.
pub(crate) fn tac_host_control_only_tail_hu(
    p: &crate::model::paragraph::Paragraph,
    table_line: usize,
) -> Option<i32> {
    tac_host_control_only_tail(p, table_line)
        .filter(|tail| tail.same_frame)
        .map(|tail| {
            tail.lines
                .iter()
                .map(|s| s.line_height + s.line_spacing)
                .sum()
        })
}

/// 표 줄 뒤 컨트롤 전용 저장 줄들.
pub(crate) struct TacHostControlOnlyTail<'a> {
    /// 표 줄 다음 줄부터 문단 끝까지의 저장 줄.
    pub lines: &'a [crate::model::paragraph::LineSeg],
    /// 모든 줄이 앞 줄의 `vpos + 줄 높이 + 줄간격` 에서 이어진다(같은 저장 쪽).
    pub same_frame: bool,
}

/// 본문 글자가 없는 표 host 문단의 표 줄 뒤 컨트롤 전용 저장 줄들.
///
/// 한/글은 이 줄도 보통 줄처럼 `앞 줄 vpos + 줄 높이 + 줄간격` 에 놓고, 그 자리가 쪽에
/// 들어가지 않으면 다음 쪽 맨 위에서 다시 시작한다(저장 vpos 가 앞 줄보다 작아진다).
/// 각 줄은 앞 줄에서 끊김 없이 잇거나 저장 쪽 재시작이어야 한다.
pub(crate) fn tac_host_control_only_tail(
    p: &crate::model::paragraph::Paragraph,
    table_line: usize,
) -> Option<TacHostControlOnlyTail<'_>> {
    use crate::model::{control::Control, paragraph::LineSeg};
    let tail = p
        .line_segs
        .get(table_line + 1..)
        .filter(|t| !t.is_empty())?;
    let steps = p.line_segs[table_line..].windows(2);
    let continues = |w: &[LineSeg]| {
        w[1].vertical_pos == w[0].vertical_pos + w[0].line_height + w[0].line_spacing
    };
    let same_frame = steps.clone().all(continues);
    let stored_flow = steps
        .clone()
        .all(|w| continues(w) || w[1].vertical_pos < w[0].vertical_pos);
    // 표 말고 다른 개체가 있으면 뒤 줄은 그 개체의 줄이다(개체 배치가 높이를 쌓는다).
    let only_one_object = p
        .controls
        .iter()
        .filter(|c| {
            matches!(
                c,
                Control::Table(_)
                    | Control::Shape(_)
                    | Control::Picture(_)
                    | Control::Equation(_)
                    | Control::Form(_)
            )
        })
        .count()
        == 1;
    (stored_flow
        && only_one_object
        && p.text.is_empty()
        && p.line_segs
            .iter()
            .all(|s| s.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0))
    .then_some(TacHostControlOnlyTail {
        lines: tail,
        same_frame,
    })
}

/// These controls do not replace the empty host paragraph's own text line.
/// Square tables have a separate exclusion/flow owner and are not included.
/// 별도 머리말/꼬리말 프레임의 표지는 본문 줄의 폭·높이를 소유하지 않는다.
/// 각주·미주는 본문 슬롯/예약을 가지므로 같은 marker로 취급하지 않는다.
pub(crate) fn control_is_body_flow_neutral_marker(
    control: &crate::model::control::Control,
) -> bool {
    matches!(
        control,
        crate::model::control::Control::Header(_) | crate::model::control::Control::Footer(_)
    ) || composer::control_is_width_neutral_marker(control)
}

pub(crate) fn empty_host_controls_are_flow_neutral(
    para: &crate::model::paragraph::Paragraph,
) -> bool {
    use crate::model::{control::Control, shape::TextWrap};
    para.controls.iter().all(|control| {
        let common = match control {
            Control::Picture(picture) => &picture.common,
            Control::Shape(shape) => shape.common(),
            Control::Table(table) => {
                return !table.common.treat_as_char
                    && matches!(
                        table.common.text_wrap,
                        TextWrap::InFrontOfText | TextWrap::BehindText
                    );
            }
            marker => return control_is_body_flow_neutral_marker(marker),
        };
        !common.treat_as_char
            && matches!(
                common.text_wrap,
                TextWrap::InFrontOfText | TextWrap::BehindText | TextWrap::Square
            )
    })
}

/// 저장 LINE_SEG 가 없는 문단이 글자 없이(공백뿐) 글앞/글뒤 표를 host 하는지.
///
/// 작은 표나 제목 표를 얹은 서식 머리 문단이다. 한/글은 이 문단에도 자기 글자 모양의
/// 줄 하나(줄높이 + 줄간격)를 주고, 글앞/글뒤 개체는 그 줄을 밀지도 지우지도 않는다.
/// 이 줄이 없으면 뒤 문단에 묶인 표가 em 줄만큼 위로 올라 앞 표와 겹친다. 구역 첫
/// 문단만의 규칙이 아니다 — 구역 중간의 host 도 같은 줄을 가진다.
///
/// 판별은 문단만 보므로 셀 문단도 해당될 수 있다. 셀 높이 측정은 별도 경로라 이
/// em 줄을 모른다 — 본문 흐름(typeset·본문 layout) 호출부에서만 쓴다.
pub(crate) fn para_is_unstored_empty_overlay_table_host(
    p: &crate::model::paragraph::Paragraph,
) -> bool {
    p.text.trim().is_empty() && para_is_unstored_overlay_table_host(p)
}

/// 저장 LINE_SEG 가 없는 문단이 글앞/글뒤 개체만 갖고 그중 표가 하나 이상인지(글자 유무 무관).
pub(crate) fn para_is_unstored_overlay_table_host(p: &crate::model::paragraph::Paragraph) -> bool {
    use crate::model::control::Control;
    use crate::model::shape::{CommonObjAttr, TextWrap};
    let overlay = |c: &CommonObjAttr| {
        !c.treat_as_char && matches!(c.text_wrap, TextWrap::InFrontOfText | TextWrap::BehindText)
    };
    p.line_segs.is_empty()
        && p.controls
            .iter()
            .any(|c| matches!(c, Control::Table(t) if overlay(&t.common)))
        && p.controls.iter().all(|c| match c {
            Control::Table(t) => overlay(&t.common),
            Control::Picture(pic) => overlay(&pic.common),
            Control::Shape(s) => overlay(s.common()),
            // 머리말/꼬리말은 자기 영역의 별도 흐름이라 이 줄을 차지하지 않는다.
            Control::SectionDef(_)
            | Control::ColumnDef(_)
            | Control::Header(_)
            | Control::Footer(_) => true,
            _ => false,
        })
}

/// [`para_is_unstored_empty_overlay_table_host`] 문단의 em 줄 `(줄높이, 줄간격, 글꼴 크기)` px.
/// typeset(빈 문단 줄박스)과 본문 layout(흐름 전진)이 같은 값을 쓴다.
pub(crate) fn unstored_overlay_table_host_line_metrics(
    p: &crate::model::paragraph::Paragraph,
    styles: &style_resolver::ResolvedStyleSet,
    para_style: Option<&style_resolver::ResolvedParaStyle>,
) -> Option<(f64, f64, f64)> {
    let font_size = section_head_overlay_host_font_size(p, styles)?;
    if font_size <= 0.0 {
        return None;
    }
    let (height, leading) = corrected_line_metrics(
        0.0,
        0.0,
        font_size,
        para_style.map_or(crate::model::style::LineSpacingType::Percent, |s| {
            s.line_spacing_type
        }),
        para_style.map_or(160.0, |s| s.line_spacing),
    );
    Some((height, leading, font_size))
}

/// 저장 줄 없는 host 의 글줄이 같은 문단의 자리차지 표 **아래**에서 시작하는지.
///
/// 자리차지 표는 자기 세로 구간에 글줄을 두지 않는다. 표 컨트롤이 글자보다 앞에 있고
/// 표 상자(오프셋 + 바깥여백 위)가 첫 줄 높이 안에서 시작하면, 그 줄은 표 위에 들어갈
/// 자리가 없어 표 아래로 내려간다.
/// 표가 글자 뒤에 있거나 오프셋이 첫 줄보다 깊으면 글줄은 표 위(앵커)에 남는다(#1549).
pub(crate) fn unstored_host_text_follows_topbottom_table(
    p: &crate::model::paragraph::Paragraph,
    styles: &style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> bool {
    use crate::model::control::Control;
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    if !para_has_no_stored_line_segs(p) {
        return false;
    }
    let Some(first_ink) = p.text.chars().position(|c| !c.is_whitespace()) else {
        return false;
    };
    let mut tables = p.controls.iter().enumerate().filter_map(|(i, c)| match c {
        Control::Table(t) => Some((i, t)),
        _ => None,
    });
    let (Some((table_index, t)), None) = (tables.next(), tables.next()) else {
        return false;
    };
    let v_off = t.common.vertical_offset as i32;
    if t.common.treat_as_char
        || !matches!(t.common.text_wrap, TextWrap::TopAndBottom)
        || !matches!(t.common.vert_rel_to, VertRelTo::Para)
        || !matches!(t.common.vert_align, VertAlign::Top)
        || v_off <= 0
        || p.control_text_positions()
            .get(table_index)
            .is_none_or(|&pos| pos > first_ink)
    {
        return false;
    }
    section_head_overlay_host_font_size(p, styles)
        .is_some_and(|font_size| hwpunit_to_px(v_off + t.outer_margin_top as i32, dpi) < font_size)
}

/// 저장 줄 없는 **빈** host 의 단독 어울림(Square) 표 기하 `(표 상단, 표 아래 추가분)` px.
///
/// 표 상단은 host 시작에서 `세로 오프셋 + 바깥여백 위` 아래다(오프셋은 바깥여백 상자의
/// 모서리). 표만 가진 빈 host 는 개체 앵커라 자기 빈 줄이 없어 표 바닥 뒤 흐름이
/// `바깥여백 아래` 만큼만 전진한다. 글앞·글뒤 장식을 함께 가진 host 는 빈 줄을 갖고,
/// 표가 단 폭을 채워 옆에 글자 띠가 없으면 그 줄은 표 밴드와 겹치는 자리에 들어갈 수
/// 없어 표 **아래**로 내려가므로, 표 바닥 뒤 흐름은 `바깥여백 아래 + host 줄(lh+ls)`
/// 만큼 더 전진한다.
///
/// 오프셋이 줄 높이 이상인 경우(구역·단 정의와 표만 가진 구역 첫 문단은 제외)와 옆 띠가
/// 있는 경우는 None 으로
/// 일반 어울림 표 경로에 남긴다. typeset(흐름 전진)과 layout(표 위치·뒤 흐름)이
/// 같은 값을 쓴다.
pub(crate) fn unstored_empty_square_table_host_geometry_px(
    p: &crate::model::paragraph::Paragraph,
    t: &crate::model::table::Table,
    column_width_px: f64,
    styles: &style_resolver::ResolvedStyleSet,
    para_style: Option<&style_resolver::ResolvedParaStyle>,
    dpi: f64,
) -> Option<(f64, f64)> {
    use crate::model::control::Control;
    use crate::model::shape::{
        CommonObjAttr, HorzAlign, HorzRelTo, TextWrap, VertAlign, VertRelTo,
    };
    // 글자 하나가 들어갈 최소 띠 — `no_lineseg_square_table_host_band` 와 같은 값.
    const MIN_BAND_HU: i32 = 2000;
    // 구역·단 정의를 함께 가진 host 의 띠가 이 값 이상이면 `inline_flow` 의 표 옆 줄
    // 경로(한/글 최소 줄 폭 1440HU, #8573)에 남긴다. 그 host 는 종전에 늘 그 경로였다.
    const MARKER_HOST_MIN_BAND_HU: i32 = 1440;

    let is_square_float =
        |c: &CommonObjAttr| !c.treat_as_char && matches!(c.text_wrap, TextWrap::Square);
    let is_overlay = |c: &CommonObjAttr| {
        !c.treat_as_char && matches!(c.text_wrap, TextWrap::InFrontOfText | TextWrap::BehindText)
    };
    if !para_has_no_stored_line_segs(p)
        || !p.text.trim().is_empty()
        || !is_square_float(&t.common)
        || !matches!(t.common.vert_rel_to, VertRelTo::Para)
        || !matches!(t.common.vert_align, VertAlign::Top)
        || !matches!(t.common.horz_rel_to, HorzRelTo::Column | HorzRelTo::Para)
        || !matches!(t.common.horz_align, HorzAlign::Left)
        || (t.common.vertical_offset as i32) < 0
    {
        return None;
    }
    let mut square_floats = 0usize;
    let mut has_overlay = false;
    let mut has_marker = false;
    for control in &p.controls {
        let common = match control {
            Control::Table(table) => &table.common,
            Control::Picture(pic) => &pic.common,
            Control::Shape(shape) => shape.common(),
            // 구역 첫 문단의 구역·단 정의처럼 앵커 줄을 차지하지 않는 제어는 이 문단을
            // "표만 가진 빈 host" 에서 빼지 않는다. 빼면 일반 어울림 경로로 떨어져
            // 세로 오프셋이 사라지고 표가 문단 상단에 붙는다.
            other if float_placement::control_leaves_table_anchor_empty(other) => {
                has_marker = true;
                continue;
            }
            _ => return None,
        };
        if is_square_float(common) {
            square_floats += 1;
        } else if is_overlay(common) {
            has_overlay = true;
        } else {
            return None;
        }
    }
    if square_floats != 1 {
        return None;
    }

    let column_width_hu = px_to_hwpunit(column_width_px, dpi);
    let offset = t.common.horizontal_offset as i32;
    let obj_left = offset - t.outer_margin_left as i32;
    let obj_right = offset + t.common.width as i32 + t.outer_margin_right as i32;
    let min_band = if has_marker {
        MARKER_HOST_MIN_BAND_HU
    } else {
        MIN_BAND_HU
    };
    if obj_left.max(0) >= min_band || column_width_hu - obj_right >= min_band {
        return None;
    }

    let char_shape_id =
        p.char_shape_id_at(0)
            .or_else(|| p.char_shapes.first().map(|cs| cs.char_shape_id))? as usize;
    let font_size = styles.char_styles.get(char_shape_id)?.font_size;
    if font_size <= 0.0 {
        return None;
    }
    let (line_height, line_spacing) = corrected_line_metrics(
        0.0,
        0.0,
        font_size,
        para_style.map_or(crate::model::style::LineSpacingType::Percent, |s| {
            s.line_spacing_type
        }),
        para_style.map_or(160.0, |s| s.line_spacing),
    );
    let line_advance = line_height + line_spacing;
    let v_off = hwpunit_to_px(t.common.vertical_offset as i32, dpi);
    let table_top = v_off + hwpunit_to_px(t.outer_margin_top as i32, dpi);
    let outer_bottom = hwpunit_to_px(t.outer_margin_bottom as i32, dpi);
    // 오프셋이 host 줄보다 깊으면 일반 어울림 경로에 남긴다. 예외는 구역·단 정의와 표만
    // 가진 구역 첫 문단이다. 이 host 는 자기 빈 줄이 없어 오프셋 위 틈에 들어갈 줄도 없고,
    // 표 상단은 오프셋이 깊어도 같은 규칙(오프셋 + 바깥여백 위)이다. 표시 컨트롤 없는 빈
    // host 의 깊은 오프셋(쪽 높이의 절반 이상 등)은 앵커 문단의 흐름 위치와 다른 기준을
    // 가리키는 문서가 있어 열지 않는다.
    if v_off >= line_advance && !(has_marker && !has_overlay) {
        return None;
    }
    if !has_overlay {
        return Some((table_top, outer_bottom));
    }
    Some((table_top, outer_bottom + line_advance))
}

/// [`para_is_unstored_empty_overlay_table_host`] 문단의 em 줄 글자 크기.
///
/// 이 문단의 한 줄에는 컨트롤 문자(구역·단 정의, 표)와 공백이 함께 놓인다. 줄 높이는
/// 그 줄 글자들의 최대 글자 크기다 — 첫 글자(공백)의 모양만 보면 컨트롤 문자 구간의
/// 더 큰 모양이 빠진다.
fn section_head_overlay_host_font_size(
    p: &crate::model::paragraph::Paragraph,
    styles: &style_resolver::ResolvedStyleSet,
) -> Option<f64> {
    p.char_shapes
        .iter()
        .filter_map(|r| styles.char_styles.get(r.char_shape_id as usize))
        .map(|s| s.font_size)
        .fold(None, |acc: Option<f64>, size| {
            Some(acc.map_or(size, |a| a.max(size)))
        })
}

/// 합성 Square 구간은 시작 위치까지의 왼쪽 여백을 이미 차지한다.
/// 이를 본문 상자의 폭으로 환산해 측정과 배치가 같은 프레임을 사용하게 하며,
/// 글꼴별 임의 허용 폭은 더하지 않는다.
pub(crate) fn synthetic_wrap_column_width(
    column_width: f64,
    margin_left: f64,
    anchor: Option<&pagination::WrapAnchorRef>,
    dpi: f64,
) -> f64 {
    let Some(anchor) = anchor.filter(|a| a.band_y_range.is_none() && a.anchor_sw > 0) else {
        return column_width;
    };
    let start = hwpunit_to_px(anchor.anchor_cs, dpi);
    let width = hwpunit_to_px(anchor.anchor_sw.max(0), dpi);
    column_width.min(width + margin_left.min(start))
}

/// 셀 문단의 저장 `LINE_SEG.vertical_pos` 를 절대 앵커로 신뢰할 수 있는지 판정한다.
///
/// `vertical_pos == 0` 은 "셀 상단"이라는 유효한 값이면서 동시에 "앵커 없음"의
/// 센티널이기도 하다. 첫 문단은 0 이 곧 셀 상단이라 그대로 신뢰하고, 두 번째 이후
/// 문단은 양수 vpos 가 저장돼 있을 때만 앵커로 쓴다.
#[inline]
pub(crate) fn first_seg_vpos_is_anchor(
    para: &crate::model::paragraph::Paragraph,
    cell_para_index: usize,
) -> bool {
    para.line_segs.first().is_some_and(|seg| {
        // 재조판 줄의 vpos는 현재 문단 안의 로컬 원점이다. 저장된 셀 절대
        // 앵커로 승격하면 첫 줄의 앞 간격을 선차감한 뒤 다시 잃게 된다.
        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && (cell_para_index == 0 || seg.vertical_pos > 0)
    })
}

/// 글자처럼 취급되는(`treat_as_char`) 그림·도형이 줄 흐름에서 차지하는 높이(px).
///
/// 조판(`typeset`)과 렌더(`layout`)가 각자 이 식을 들고 있었고, 도형 쪽 정의가
/// 서로 달랐다 — 렌더는 [`ShapeObject::flow_height_hu`], 조판은 저장 프레임만.
/// 같은 속성의 정의는 하나여야 하므로(#4333) 두 경로가 이 함수를 공유한다.
#[inline]
pub(crate) fn tac_object_flow_height_px(
    ctrl: &crate::model::control::Control,
    dpi: f64,
) -> Option<f64> {
    tac_object_flow_height_hu(ctrl).map(|height_hu| hwpunit_to_px(height_hu, dpi))
}

/// [`tac_object_flow_height_px`] 와 같은 값의 HWPUNIT 판. 저장 `LineSeg.line_height`
/// 와 직접 견주는 자리는 dpi 를 거치지 않아야 반올림 없이 같은 줄을 짚는다.
#[inline]
pub(crate) fn tac_object_flow_height_hu(ctrl: &crate::model::control::Control) -> Option<i32> {
    use crate::model::control::Control;
    match ctrl {
        Control::Picture(pic) if pic.common.treat_as_char => {
            Some(composer::inline_picture_size_hu(pic).1)
        }
        Control::Shape(shape) if shape.common().treat_as_char => Some(shape.flow_height_hu()),
        _ => None,
    }
}

/// 저장 줄 높이가 문단의 인라인 개체 하나로 설명될 때, 그 개체의 흐름 높이(px).
///
/// "이 줄은 인라인 개체가 소유한 줄인가" 를 묻는 술어다. 조판과 렌더가 같은 줄에
/// 같은 답을 내지 않으면 그 줄의 예약 높이가 갈리므로(#4333) 정의는 하나다.
pub(crate) fn line_owning_tac_object_height_px(
    para: &crate::model::paragraph::Paragraph,
    raw_line_height: f64,
    dpi: f64,
) -> Option<f64> {
    para.controls
        .iter()
        .filter_map(|ctrl| tac_object_flow_height_px(ctrl, dpi))
        .find(|height| {
            *height > 8.0 && raw_line_height + 4.0 >= *height && raw_line_height <= *height + 8.0
        })
}

fn para_text_is_picture_only_host(para: &crate::model::paragraph::Paragraph) -> bool {
    para.text.chars().all(|ch| {
        ch.is_whitespace()
            || ch == '\u{FFFC}'
            || ch <= '\u{001F}'
            || ('\u{E000}'..='\u{F8FF}').contains(&ch)
    })
}

/// 원본의 다음 줄 원점이 닫는 안내 줄 슬롯. 다음 줄 그림·도형의 높이를
/// 앞 안내 줄의 소유로 취급하지 않는다. 같은 text_start의 개체 줄과
/// 재조판 줄은 이 계약으로 축소하지 않는다.
pub(crate) fn stored_picture_guide_line_height_px(
    para: &crate::model::paragraph::Paragraph,
    composed: &composer::ComposedParagraph,
    line_index: usize,
    dpi: f64,
) -> Option<f64> {
    picture_guide_height_for_lines(para, composed.lines.len(), line_index, dpi)
}

// 높이 측정과 강제 쪽 경계가 같은 저장 줄과 개체의 소유 관계를 판정한다.
fn picture_guide_height_for_lines(
    para: &crate::model::paragraph::Paragraph,
    line_count: usize,
    line_index: usize,
    dpi: f64,
) -> Option<f64> {
    use crate::model::{control::Control, paragraph::LineSeg};

    if para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || line_count != para.line_segs.len()
    {
        return None;
    }
    let line = para.line_segs.get(line_index)?;
    let next = para.line_segs.get(line_index + 1)?;
    if (line.tag | next.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.vertical_pos < 0
        || line.text_height <= 0
        || line.text_height >= line.line_height
        || line.line_spacing < 0
        || next.text_start <= line.text_start
        || line
            .vertical_pos
            .checked_add(line.text_height)?
            .checked_add(line.line_spacing)?
            != next.vertical_pos
    {
        return None;
    }
    if next.line_height != line.line_height {
        return None;
    }
    let mut next_owns_height = false;
    for (index, control) in para.controls.iter().enumerate() {
        // 전면 개체의 쪽 분할과 마찬가지로 그림과 글상자 등 도형을 함께 본다.
        let common = match control {
            Control::Picture(picture) => &picture.common,
            Control::Shape(shape) => shape.common(),
            Control::Table(table) => &table.common,
            _ => continue,
        };
        if !common.treat_as_char {
            continue;
        }
        let owner = layout::control_line_seg_index(para, index);
        if owner == Some(line_index) {
            return None;
        }
        next_owns_height |= owner == Some(line_index + 1)
            && !matches!(control, Control::Table(_))
            && i64::from(common.height) == i64::from(line.line_height);
    }
    next_owns_height.then(|| hwpunit_to_px(line.text_height, dpi))
}

/// 쪽 분할 칸의 그림-only 문단에서, 합성 줄이 담은 TAC 그림의 흐름 높이.
///
/// 저장 LINE_SEG 가 글줄만 담아도 그 줄의 TAC 그림은 자기 높이만큼 칸 조각
/// 회계에 들어가야 한다 (#6114: 312px 차트가 26px 만 전진해 아래 표가 겹침).
/// 본문과 섞인 줄에는 쓰지 않는다 — 일반 칸 글줄까지 그림 높이로 키우면
/// 칸 상자 밖으로 글이 밀려 text-overlap 이 는다.
pub(crate) fn composed_line_tac_object_height_px(
    para: &crate::model::paragraph::Paragraph,
    composed: &composer::ComposedParagraph,
    line_idx: usize,
    dpi: f64,
) -> Option<f64> {
    if !para_text_is_picture_only_host(para) {
        return None;
    }
    let line = composed.lines.get(line_idx)?;
    let start = line.char_start;
    let end = composed
        .lines
        .get(line_idx + 1)
        .map(|next| next.char_start)
        .unwrap_or_else(|| para.text.chars().count().saturating_add(1))
        .max(start.saturating_add(1));

    let mut max_h = 0.0f64;
    for &(pos, _, ci) in &composed.tac_controls {
        if pos < start || pos >= end {
            continue;
        }
        if let Some(height) = para
            .controls
            .get(ci)
            .and_then(|ctrl| tac_object_flow_height_px(ctrl, dpi))
        {
            max_h = max_h.max(height);
        }
    }

    if max_h <= 0.5 && para_text_is_picture_only_host(para) {
        let heights: Vec<f64> = para
            .controls
            .iter()
            .filter_map(|ctrl| tac_object_flow_height_px(ctrl, dpi))
            .filter(|height| *height > 0.5)
            .collect();
        if heights.len() == 1 && line_idx == 0 {
            max_h = heights[0];
        } else if heights.len() > 1
            && line_idx < heights.len()
            && composed.lines.len() == heights.len()
        {
            max_h = heights[line_idx];
        } else if line_idx == 0 && composed.lines.len() <= 1 {
            max_h = heights.into_iter().fold(0.0, f64::max);
        }
    }

    (max_h > 0.5).then_some(max_h)
}

/// 셀의 저장 vpos 흐름이 문단 위치를 구분해 담고 있는지 ("사다리" 온전성).
///
/// 셀 안 문단이 전부 `vpos == 0` 으로 저장된 문서(중첩 표 안쪽 셀에서 흔하다)에서는
/// 저장 흐름이 문단 위치를 구분하지 못한다. 이 경우 다음 세 가지가 모두 성립하지
/// 않으므로 저장 지오메트리를 신뢰해선 안 된다.
///
/// - 문단별 절대 배치 — 전 문단이 셀 상단 한 y 로 리셋된다
/// - `max(vpos + lh)` 기반 셀 높이 — 1문단분으로 붕괴한다
/// - `para_top + 중첩표 높이` 의 max 합성 — 텍스트와 중첩 표가 서로를 가린다
#[inline]
pub(crate) fn cell_vpos_ladder_is_intact(
    paragraphs: &[crate::model::paragraph::Paragraph],
) -> bool {
    paragraphs.iter().enumerate().all(|(idx, para)| {
        // 0 위치 자체는 유효하다. 텍스트가 전진하는 연속 줄의 위치가 모두 0이고
        // 같은 줄의 가로 조각이나 page/column 전환이 아닐 때만 앵커 부재로 본다.
        // 같은 text_start의 중복과 양수 위치에서 0으로 돌아오는 저장 리셋은 보존한다.
        first_seg_vpos_is_anchor(para, idx)
            && !para.line_segs.windows(2).enumerate().any(|(i, pair)| {
                let (prev, seg) = (&pair[0], &pair[1]);
                prev.vertical_pos == 0
                    && seg.vertical_pos == 0
                    && seg.text_start > prev.text_start
                    && !seg.is_first_line_of_page()
                    && !seg.is_first_line_of_column()
                    && !height_measurer::stored_seg_is_row_fragment(para, i + 1)
            })
    })
}

/// [#9960] 칸의 저장 vpos 가 단조 증가할 때 흐름의 끝(마지막 줄 끝, HU).
///
/// 같은 vpos 에 놓인 가로 조각들은 한 줄로 보고 그 중 가장 큰 끝을 쓴다. vpos 가
/// 한 번이라도 되감기면(쪽·단·조각 경계) 마지막 줄이 흐름 끝이 아니므로 `None`.
/// 음수 줄간격이 없으면 결과는 `max(vpos + lh)` 와 같다.
pub(crate) fn stored_cell_monotonic_flow_end_hu(
    paragraphs: &[crate::model::paragraph::Paragraph],
) -> Option<i32> {
    // (vpos, 실제 줄 끝, 음수 줄간격이 허용하는 다음 줄 원점)
    let mut last: Option<(i32, i32, i32)> = None;
    for seg in paragraphs.iter().flat_map(|para| para.line_segs.iter()) {
        if seg.vertical_pos < 0 || seg.line_height <= 0 {
            continue;
        }
        let end = seg.vertical_pos.saturating_add(seg.line_height);
        let next_origin = end.saturating_add(seg.line_spacing.min(0));
        last = match last {
            None => Some((seg.vertical_pos, end, next_origin)),
            Some((vpos, _, min_origin)) if seg.vertical_pos > vpos => {
                // 단순히 시작 좌표가 증가한다는 이유로 큰 개체 줄의
                // 점유를 버리지 않는다. 겹침은 저장 음수 간격이 설명해야 한다.
                if seg.vertical_pos < min_origin {
                    return None;
                }
                Some((seg.vertical_pos, end, next_origin))
            }
            Some((vpos, prev_end, min_origin)) if seg.vertical_pos == vpos => {
                Some((vpos, prev_end.max(end), min_origin.max(next_origin)))
            }
            Some(_) => return None,
        };
    }
    last.map(|(_, end, _)| end)
}

/// [#6923] 이 칸의 저장 사다리가 **줄 상자를 계통적으로 겹쳐** 적었는가.
///
/// 줄 전진(`다음 vpos − 이 vpos`)이 줄 높이보다 작은 걸음이 셋 이상이면 그 사다리의
/// 서명이다(한두 건은 우연). `line_spacing` 이 음수인 옛 문서에서 나온다 —
/// `148738070` 1쪽 감싼 칸: `p2 vpos 9800 lh 1400 ls −560 → p3 vpos 10640`.
pub(crate) fn cell_uses_overlapping_line_boxes(
    paragraphs: &[crate::model::paragraph::Paragraph],
) -> bool {
    let segs: Vec<&crate::model::paragraph::LineSeg> = paragraphs
        .iter()
        .flat_map(|para| para.line_segs.iter())
        .filter(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
        .collect();
    segs.windows(2)
        .filter(|w| {
            let prev_end = w[0].vertical_pos.saturating_add(w[0].line_height);
            w[1].vertical_pos >= w[0].vertical_pos && w[1].vertical_pos < prev_end
        })
        .count()
        >= 3
}

/// [#6923] 겹침 걸음 사다리에서 **빈 줄 문단이 실제로 점유하는 전진(HWPUNIT)**.
///
/// 저장 사다리가 이 줄의 점유를 직접 말한다 — 다음 문단의 저장 `vpos` 까지의 거리다.
/// 겹침 사다리에서는 줄 높이(`lh`)가 점유가 아니다. 접어서 0 으로 두면 뒤따르는 내용이
/// 그만큼 위로 올라가고(`148738070` 1쪽 중첩 표 −15.9px), 반대로 `lh` 를 쓰면 아래로
/// 내려간다. 측정(`cell_units`)과 배치(`layout_horizontal_cell_paragraphs`)가 이 한
/// 결과를 함께 소비한다.
///
/// 전진이 줄 높이를 넘으면 겹침 걸음이 아니라 평범한 줄이므로 기존 보존 경로가 판정한다.
/// 되감김(전진 ≤ 0)도 이 규칙의 대상이 아니다.
///
/// [#8981] 저장 차이는 이 줄의 위끝에서 다음 문단 줄의 위끝까지이므로 이 문단의 뒤 간격과
/// 다음 문단의 앞 간격 띠를 함께 담는다. 두 소비자는 다음 문단에서 앞 간격을 다시 더하고,
/// 이 문단의 앞 간격을 적용하기 전 커서에 결과를 더한다. 그래서 돌려주는 값(px)은
/// `stored_empty_successor_geometry` 와 같이 `현재 앞 간격 + 저장 차이 − 다음 앞 간격` 이다
/// (평가결과서 칸: 6456 → 7536HU 에 다음 앞 간격 300HU 포함).
pub(crate) fn stored_overlap_spacer_advance(
    paragraphs: &[crate::model::paragraph::Paragraph],
    para_idx: usize,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    let synthetic = |seg: &crate::model::paragraph::LineSeg| {
        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
    };
    let para = paragraphs.get(para_idx)?;
    if !para.text.trim().is_empty() || !para.controls.is_empty() {
        return None;
    }
    let seg = match para.line_segs.as_slice() {
        [seg] if !synthetic(seg) && seg.line_height > 0 => seg,
        _ => return None,
    };
    let next_para = paragraphs.get(para_idx + 1)?;
    let next = next_para.line_segs.first()?;
    if synthetic(next) {
        return None;
    }
    let forward = i64::from(next.vertical_pos) - i64::from(seg.vertical_pos);
    // [docs#1101] 전진 0 은 되감김이 아니라 줄 전진(`lh + ls`)이 0 인 겹침 빈 줄이다.
    // 그 줄도 자기 앞 간격은 점유한다 — 50627 p[18](앞 간격 500HU, lh 1200 ls −1200)의
    // 저장 vpos 는 앞 문단 끝 + 500 이고 다음 문단과 같다. 접으면 앞 간격째 사라진다.
    if forward < 0 || forward > i64::from(seg.line_height) {
        return None;
    }
    let spacing_before = |p: &crate::model::paragraph::Paragraph| {
        styles
            .para_styles
            .get(p.para_shape_id as usize)
            .map_or(0.0, |style| style.spacing_before)
    };
    let current_before = cell_paragraph_spacing_before(para, para_idx, spacing_before(para));
    let advance = current_before + hwpunit_to_px(forward as i32, dpi) - spacing_before(next_para);
    (advance >= 0.0).then_some(advance)
}

/// [#2287] 저장 LINE_SEG 없는 빈 anchor 문단의 TAC(글자처럼) 그림/도형 플로우
/// 줄 메트릭 합성. 컨트롤 폭을 가용 폭에 greedy wrap 하여 줄별
/// (최대 높이, leading) 을 돌려준다.
///
/// 한글은 글자처럼 개체를 줄박스로 취급해 그림 높이만큼 본문 흐름을 전진시키나,
/// rhwp 는 composed lines 가 비면(빈 텍스트 + 컨트롤) 문단 높이가 0 으로 붕괴해
/// 차트/스캔 그림 수십 장이 한 쪽에 응축된다 (미래부 정서분석 88 vs 한글 129쪽,
/// 농촌 S-OJT 꼬리 26쪽 응축 — 10k 서베이 r14 대형 음수 델타 지배 성분).
/// 호출부는 pairs 가 빈 경우(합성 폴백 실패 후)에만 사용한다.
///
/// [#7079] 두 번째 값(leading)은 **개체 높이가 아니라 호스트 문단의 글자모양·줄간격**에서
/// 나온다 — `tac_object_stack_line_leading_px` 를 본다. 문단 전진은 `높이 + leading` 이며,
/// 개체 잉크 위치는 유지하고 leading 을 줄 **뒤** 간격으로 소비한다. 렌더·측정·조판은
/// 같은 높이와 간격의 합으로 다음 줄을 전진시킨다.
pub(crate) fn tac_object_stack_line_metrics(
    para: &crate::model::paragraph::Paragraph,
    dpi: f64,
    available_width_px: Option<f64>,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    para_style: Option<&crate::renderer::style_resolver::ResolvedParaStyle>,
) -> Option<Vec<(f64, f64)>> {
    match tac_object_stack_line_metrics_with_storage(
        para,
        dpi,
        available_width_px,
        styles,
        para_style,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn tac_object_stack_line_metrics_with_storage<S: crate::storage::Storage>(
    para: &crate::model::paragraph::Paragraph,
    dpi: f64,
    available_width_px: Option<f64>,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    para_style: Option<&crate::renderer::style_resolver::ResolvedParaStyle>,
    storage: &S,
) -> Result<Option<Vec<(f64, f64)>>, S::Error> {
    if !para_has_no_stored_line_segs(para) {
        return Ok(None);
    }
    let mut has_object = false;
    for_each_tac_object_stack_slot(para, dpi, available_width_px, |_| has_object = true);
    if !has_object {
        return Ok(None);
    }
    let leading = tac_object_stack_line_leading_px(para, styles, para_style);
    let mut lines: Vec<(f64, f64)> = Vec::new();
    let mut failure = None;
    for_each_tac_object_stack_slot(para, dpi, available_width_px, |slot| {
        if failure.is_some() {
            return;
        }
        if slot.row == lines.len() {
            if let Err(error) = storage.push(&mut lines, (0.0, leading)) {
                failure = Some(error);
                return;
            }
        }
        let line = &mut lines[slot.row];
        line.0 = line.0.max(slot.height);
    });
    if let Some(error) = failure {
        return Err(error);
    }
    Ok((!lines.is_empty()).then_some(lines))
}

/// [#10774] 저장 줄 없는 칸의 빈 문단에 글자처럼 취급(TAC) 그림·도형만 있을 때의 문단 흐름 높이(px).
///
/// 한/글 출력(`samples/issue10774/nested_tac_picture_followed_by_text.hwpx`)에서 줄간격이 100%를
/// 넘는 문단의 줄바꿈된 TAC 그림 줄 사이와 후속 문단 앞에는 각각 `leading`이 들어가고,
/// 칸의 마지막 문단 마지막 줄에서만 한/글 셀 규약대로 꼬리 `leading`을 생략한다.
/// 줄간격 100%(`leading = 0`)인 `#10114` 표본에서는 종전 줄 높이 합과 동일하다.
/// 표가 함께 있는 문단은 중첩 표 회계가 소유하므로 제외한다.
pub(crate) fn tac_object_stack_cell_para_height_px(
    para: &crate::model::paragraph::Paragraph,
    dpi: f64,
    available_width_px: Option<f64>,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    para_style: Option<&crate::renderer::style_resolver::ResolvedParaStyle>,
    is_last_para: bool,
) -> Option<f64> {
    match tac_object_stack_cell_para_height_px_with_storage(
        para,
        dpi,
        available_width_px,
        styles,
        para_style,
        is_last_para,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

/// 저장 줄 없는 TAC 그림·도형 전용 합성 줄 경로에 진입할 수 있는 문단인지.
///
/// 글자처럼 취급 그림·도형과 폭을 점유하지 않는 메타데이터(책갈피·단·구역·쪽번호·머리말/꼬리말)만
/// 허용한다. 중첩 표(`Table`)·수식(`Equation`)·양식 개체(`FormObject`) 등 별도 폭·높이 회계가
/// 필요한 컨트롤이 섞여 있으면 기존 경로를 유지한다.
pub(crate) fn para_allows_unstored_tac_object_stack(
    para: &crate::model::paragraph::Paragraph,
) -> bool {
    use crate::model::control::Control;
    para.controls.iter().all(|c| match c {
        Control::Picture(p) => p.common.treat_as_char,
        Control::Shape(s) => s.common().treat_as_char,
        Control::Bookmark(_)
        | Control::ColumnDef(_)
        | Control::SectionDef(_)
        | Control::PageNumberPos(_)
        | Control::NewNumber(_)
        | Control::IndexMark(_)
        | Control::PageNumCtrl(_)
        | Control::PageHide(_)
        | Control::HiddenComment(_)
        | Control::Header(_)
        | Control::Footer(_) => true,
        _ => false,
    })
}

/// [#7079/#10774] 저장 줄 없는 TAC 개체 문단의 폴백 `(line_height, line_spacing)` 쌍.
///
/// 양수/0 leading에서는 기존처럼 `(sum(lh), sum(ls))`를 반환하고,
/// sub-100% 음수 leading에서는 줄 전진 하한 0과 잉크 하단 보호를 적용해
/// 측정(`tac_object_stack_cell_para_height_px`)과 후속 문단 원점이 일치하게 한다.
pub(crate) fn tac_object_stack_paragraph_fallback_metrics(metrics: &[(f64, f64)]) -> (f64, f64) {
    if metrics.iter().all(|&(_, ls)| ls >= 0.0) {
        let height: f64 = metrics.iter().map(|(h, _)| *h).sum();
        let leading: f64 = metrics.iter().map(|(_, s)| *s).sum();
        return (height, leading);
    }
    let mut flow_advance = 0.0f64;
    let mut max_ink_bottom = 0.0f64;
    for &(lh, ls) in metrics {
        let row_top = flow_advance;
        max_ink_bottom = max_ink_bottom.max(row_top + lh);
        flow_advance += (lh + ls).max(0.0);
    }
    (max_ink_bottom, (flow_advance - max_ink_bottom).max(0.0))
}

pub(crate) fn tac_object_stack_cell_para_height_px_with_storage<S: crate::storage::Storage>(
    para: &crate::model::paragraph::Paragraph,
    dpi: f64,
    available_width_px: Option<f64>,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    para_style: Option<&crate::renderer::style_resolver::ResolvedParaStyle>,
    is_last_para: bool,
    storage: &S,
) -> Result<Option<f64>, S::Error> {
    if para
        .controls
        .iter()
        .any(|c| matches!(c, crate::model::control::Control::Table(_)))
    {
        return Ok(None);
    }
    let avail = available_width_px.map(|width| {
        let margin_l = para_style.map_or(0.0, |s| s.margin_left);
        let margin_r = para_style.map_or(0.0, |s| s.margin_right);
        (width - margin_l - margin_r).max(0.0)
    });
    let Some(metrics) =
        tac_object_stack_line_metrics_with_storage(para, dpi, avail, styles, para_style, storage)?
    else {
        return Ok(None);
    };
    let last_idx = metrics.len().saturating_sub(1);
    let mut flow_advance = 0.0f64;
    let mut max_ink_bottom = 0.0f64;
    for (i, &(lh, ls)) in metrics.iter().enumerate() {
        let row_top = flow_advance;
        max_ink_bottom = max_ink_bottom.max(row_top + lh);
        let advance = if is_last_para && i == last_idx {
            lh
        } else {
            (lh + ls).max(0.0)
        };
        flow_advance += advance;
    }
    Ok(Some(flow_advance.max(max_ink_bottom)))
}

/// [#10114/#10774] 저장 줄 없는 TAC 개체 합성 줄별 시작 y(문단 원점 기준, px).
///
/// 앞 줄들의 `lh + ls`를 누적하되, sub-100% 음수 leading이 개체 높이보다 커도
/// 다음 줄 원점이 앞 줄 위로 역전되지 않도록 줄 전진 하한을 0으로 유지한다.
pub(crate) fn tac_object_stack_row_tops(
    para: &crate::model::paragraph::Paragraph,
    dpi: f64,
    available_width_px: Option<f64>,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    para_style: Option<&crate::renderer::style_resolver::ResolvedParaStyle>,
) -> Vec<f64> {
    tac_object_stack_line_metrics(para, dpi, available_width_px, styles, para_style).map_or_else(
        Vec::new,
        |rows| {
            rows.iter()
                .scan(0.0, |top, &(h, ls)| {
                    let start = *top;
                    *top += (h + ls).max(0.0);
                    Some(start)
                })
                .collect()
        },
    )
}

/// 저장 줄 없는 TAC 개체 줄 구성의 한 개체 자리.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TacObjectStackSlot {
    /// 문단 컨트롤 인덱스.
    pub control: usize,
    /// 0부터 세는 합성 줄 번호.
    pub row: usize,
    /// 같은 줄에서 이 개체 앞의 폭 합(px).
    pub x: f64,
    pub width: f64,
    pub height: f64,
}

/// [#10114] 저장 줄 없는 문단의 글자처럼 취급 그림·도형을 가용 폭에 차례로 채운
/// 줄 구성. [`tac_object_stack_line_metrics`] 의 줄 높이·전진과 칸 그림 배치의 줄 소속이
/// 이 하나의 결과를 소비한다 — 같은 줄의 개체는 한 줄 높이로, 넘친 개체는 다음 줄로 간다.
pub(crate) fn for_each_tac_object_stack_slot(
    para: &crate::model::paragraph::Paragraph,
    dpi: f64,
    available_width_px: Option<f64>,
    mut visit: impl FnMut(TacObjectStackSlot),
) {
    use crate::model::control::Control;
    if !para_has_no_stored_line_segs(para) {
        return;
    }
    let avail = available_width_px.unwrap_or(f64::INFINITY).max(1.0);
    let mut row = 0usize;
    let mut line_w = 0.0f64;
    for (control, c) in para.controls.iter().enumerate() {
        let (width_hu, height_hu) = match c {
            Control::Picture(pic) if pic.common.treat_as_char => {
                crate::renderer::composer::inline_picture_occupied_size_hu(pic)
            }
            Control::Shape(s) if s.common().treat_as_char => {
                crate::renderer::composer::inline_shape_occupied_size_hu(s)
            }
            _ => continue,
        };
        let width = hwpunit_to_px(width_hu, dpi);
        let height = hwpunit_to_px(height_hu, dpi);
        if height <= 0.5 {
            continue;
        }
        if line_w > 0.0 && line_w + width > avail + 0.5 {
            row += 1;
            line_w = 0.0;
        }
        visit(TacObjectStackSlot {
            control,
            row,
            x: line_w,
            width,
            height,
        });
        line_w += width;
    }
}

/// 저장 줄이 없는 문단의 텍스트가 줄을 따로 만들지 않는지 — 비었거나, 줄 머리의 글자처럼
/// 취급 표 하나 **뒤의 공백뿐**이다.
///
/// 한/글은 말미 공백에 줄상자를 주지 않는다(#7500·#7160 `absorb_whitespace_only_rows`).
/// 표가 줄 머리에서 줄을 소유하고 그 뒤 공백은 표 줄 끝에 걸리므로, 텍스트가 빈 문단과
/// 같은 표 줄 하나만 남는다. 공백 줄을 따로 두면 표 아래에 em 줄 하나가 더 생겨 뒤 내용을
/// 그만큼 밀어낸다(`samples/issue8574`: 한/글 저장본은 표 줄 하나만
/// 저장하고, 줄을 지운 파일도 한/글 2020·2024 Print 가 같은 자리에 뒤 문단을 둔다).
/// 표 앞에 공백이 있거나, 가시 글자나 다른 글자처럼 취급 개체가 있으면 줄 구성이 달라지므로
/// 대상이 아니다 — 그 줄들은 줄 나눔이 정한다.
pub(crate) fn tac_table_host_text_is_line_tail(para: &crate::model::paragraph::Paragraph) -> bool {
    use crate::model::control::Control;
    if para.text.is_empty() {
        return true;
    }
    if !para
        .text
        .chars()
        .all(|c| matches!(c, ' ' | '\t' | '\u{3000}'))
    {
        return false;
    }
    let mut inline_objects = para
        .controls
        .iter()
        .zip(para.control_text_positions())
        .filter(|(control, _)| match control {
            Control::Table(t) => t.common.treat_as_char,
            Control::Picture(p) => p.common.treat_as_char,
            Control::Shape(s) => s.common().treat_as_char,
            Control::Equation(_) | Control::Form(_) => true,
            _ => false,
        });
    matches!(
        (inline_objects.next(), inline_objects.next()),
        (Some((Control::Table(_), 0)), None)
    )
}

/// [#7418] 저장 줄 없는 문단의 글자처럼 취급 **표** 줄 — `(표 높이, 줄 뒤 leading)`.
///
/// 조성기는 글자 없이 표 하나만 든 문단에 줄을 만들지 않는다. 표 높이는 표 배치
/// (`place_table_with_text` 의 `table_total_height`, 바깥 여백 포함)가 따로 계상하지만, 그 줄의
/// **줄간격**은 문단 형식 높이에만 실리므로 줄이 없으면 통째로 빠졌다. 한/글 2024 합성 문서
/// (`samples/issue7418/tac_host_line_synthetic`, 글자 10·17pt × 줄간격 100·160·200% × 표 높이
/// 1716·3014)의 저장 줄은 12조합 모두 `vertsize = 표 높이 + 바깥 여백`,
/// `spacing = 글자 크기 × (줄간격 − 100%)` 이다 — 그림·도형 줄(`#7079`)과 같은 leading 이다.
/// 높이는 바깥 여백을 뺀 표 높이다(여백은 `tac_outer_margin_v_px` 가 예산에 더한다).
pub(crate) fn tac_table_host_line_metrics(
    para: &crate::model::paragraph::Paragraph,
    dpi: f64,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    para_style: Option<&crate::renderer::style_resolver::ResolvedParaStyle>,
) -> Option<(f64, f64)> {
    use crate::model::control::Control;
    if !para_has_no_stored_line_segs(para) || !tac_table_host_text_is_line_tail(para) {
        return None;
    }
    let height = para
        .controls
        .iter()
        .filter_map(|c| match c {
            Control::Table(t) if t.common.treat_as_char => {
                Some(hwpunit_to_px(t.common.height as i32, dpi))
            }
            _ => None,
        })
        .fold(None, |acc: Option<f64>, h| {
            Some(acc.map_or(h, |a| a.max(h)))
        })?;
    Some(
        tac_table_affect_line_spacing_metrics(para, dpi, styles, para_style).unwrap_or((
            height,
            tac_object_stack_line_leading_px(para, styles, para_style),
        )),
    )
}

/// #8320: a single fresh TAC table with affectLSpacing uses the object frame
/// instead of the host font for percentage leading. Shared by synthesis,
/// measurement, and paint. Based on the public #8320 reproduction and patch.
pub(crate) fn tac_table_affect_line_spacing_metrics(
    para: &crate::model::paragraph::Paragraph,
    dpi: f64,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    para_style: Option<&crate::renderer::style_resolver::ResolvedParaStyle>,
) -> Option<(f64, f64)> {
    use crate::model::control::Control;
    if !para_has_no_stored_line_segs(para) || !para.text.is_empty() {
        return None;
    }
    let [Control::Table(table)] = para.controls.as_slice() else {
        return None;
    };
    if !table.common.treat_as_char || !table.common.affect_line_spacing {
        return None;
    }
    let style = para_style?;
    if style.line_spacing_type != LineSpacingType::Percent
        || !style.line_spacing.is_finite()
        || style.line_spacing <= 100.0
    {
        return None;
    }
    let char_shape_id = para
        .char_shape_id_at(0)
        .or_else(|| para.char_shapes.first().map(|shape| shape.char_shape_id))?;
    let font_size = styles.char_styles.get(char_shape_id as usize)?.font_size;
    let frame_hu = i64::from(table.common.height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    let frame = hwpunit_to_px(i32::try_from(frame_hu).ok()?, dpi);
    if !font_size.is_finite() || font_size <= 0.0 || frame <= font_size {
        return None;
    }
    Some((
        hwpunit_to_px(i32::try_from(table.common.height).ok()?, dpi),
        frame * (style.line_spacing - 100.0) / 100.0,
    ))
}

/// 저장 줄 없이 다시 만드는 제어 전용 문단의 나눔 표시 글자 크기.
fn unstored_control_paragraph_end_font_size(
    para: &crate::model::paragraph::Paragraph,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
) -> Option<f64> {
    if !para.line_segs.is_empty() {
        return None;
    }
    let end = para.char_shapes.last()?;
    if end.start_pos.checked_add(1) != Some(para.char_count) {
        return None;
    }
    para.empty_control_stream_position(0)?;
    styles
        .char_styles
        .get(end.char_shape_id as usize)
        .map(|style| style.font_size)
}

/// [#7079] 합성 TAC 줄의 leading — 호스트 문단의 글자 크기와 문단 줄간격에서 나온다.
///
/// 저장 사다리 둘이 그 값을 못박는다. 156060125 2쪽은 `p[11] vpos=30525 lh=600 ls=0`
/// 다음 `p[13] vpos=61874` 라 그림 문단이 30749HU 를 차지하는데 그림은 29997HU 다 —
/// 남는 752HU 는 글자 20.0px · 150% 의 `20.0 * 0.5 = 10.0px(750HU)` 다. 156596828
/// 1쪽은 남는 값이 720HU 이고 글자 16.0px · 160% → `16.0 * 0.6 = 9.6px(720HU)` 로
/// 정확히 같다. 개체 높이는 29997 vs 2023 으로 14배 다른데 이 몫은 글자에서만 나온다.
///
/// 그 몫의 위치는 같은 96dpi 래스터에서 비교한다. 156060125 2쪽 한컴 engine 2020
/// 출력은 앞 본문줄→도해 잉크 84px, 도해→뒤 상자 360px 이다. leading 을 개체 뒤에
/// 두면 86px/360px, 앞에 두면 96px/350px 이므로 개체 잉크는 그대로 두고 뒤 간격에
/// 반영한다. 서로 다른 glyph bbox·TextLine 좌표를 섞은 초기 실측은 사용하지 않는다.
///
/// 빈 문단 폴백(`empty_no_lineseg_paragraph_metrics`)과 같은 `corrected_line_metrics`
/// 계약을 쓰되 줄 높이는 개체가 정하므로 간격 몫만 취한다. 글자모양·문단모양을 못 찾거나
/// Percent 가 아닌 종류(그 계약에서 간격이 0 이거나 줄 높이에 흡수된다)는 0 이다.
pub(crate) fn tac_object_stack_line_leading_px(
    para: &crate::model::paragraph::Paragraph,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    para_style: Option<&crate::renderer::style_resolver::ResolvedParaStyle>,
) -> f64 {
    // 합성 tag(`0x8000_0000`) seg 라도 **저장된 seg 가 있으면** 그 줄의 높이·baseline 이
    // 개체 배치의 근거다 — 거기에 leading 을 얹으면 baseline 정렬 위로 개체가 밀린다
    // (#6708 tac-img-02: 글자 264px → 158px 이동). leading 은 seg 가 아예 없어 줄을
    // 통째로 합성한 문단에서만 나온다. `#2287` 의 높이 합성 범위는 그대로 둔다.
    if !para.line_segs.is_empty() {
        return 0.0;
    }
    // 제어 문자만 있는 완전한 원본 스트림에서는 문단 나눔 표시의
    // 글자 모양을 줄 뒤 간격에 쓴다. 개체의 물리 높이는 해당 상자에서 나온다.
    let Some(font_size) = unstored_control_paragraph_end_font_size(para, styles).or_else(|| {
        para.char_shape_id_at(0)
            .or_else(|| para.char_shapes.first().map(|shape| shape.char_shape_id))
            .and_then(|id| styles.char_styles.get(id as usize))
            .map(|style| style.font_size)
    }) else {
        return 0.0;
    };
    if font_size <= 0.0 {
        return 0.0;
    }
    let Some(style) = para_style else {
        return 0.0;
    };
    corrected_line_metrics(
        0.0,
        0.0,
        font_size,
        style.line_spacing_type,
        style.line_spacing,
    )
    .1
}

/// HWPUNIT을 픽셀로 변환
#[inline]
pub fn hwpunit_to_px(hwpunit: i32, dpi: f64) -> f64 {
    hwpunit as f64 * dpi / HWPUNIT_PER_INCH
}

/// 해당 문단까지 명시한 마지막 단 종류를 읽는다. 정의가 없거나 주소가 잘못되면 추정하지 않는다.
pub(crate) fn declared_column_type_at(
    paragraphs: &[crate::model::paragraph::Paragraph],
    index: usize,
) -> Option<crate::model::page::ColumnType> {
    paragraphs.get(..=index)?.iter().rev().find_map(|para| {
        para.controls.iter().find_map(|control| match control {
            crate::model::control::Control::ColumnDef(definition) => Some(definition.column_type),
            _ => None,
        })
    })
}

#[derive(Clone, Copy)]
pub(crate) enum InlineHeadingBoundary {
    /// 한 단을 차지하는 자리차지 표의 물리 높이와 바깥 여백(HU).
    BlockTable(i32),
    Heading,
    Notice,
    /// 일반 다단 구역이 다단 나누기로 다음 일반 다단 구역에 이어진다. 구역 정의의
    /// 단 사이 간격은 같은 쪽의 서로 다른 다단 사이 간격이므로, 앞 구역 각 단의
    /// 마지막 저장 줄 끝 중 가장 낮은 곳에서 그 간격만큼 띄운다.
    StackedColumns,
}

/// 닫힌 다단 머리표와 단일 단 안내 문단의 경계를 원본 단 정의에서 찾는다.
pub(crate) fn inline_heading_boundary(
    paragraphs: &[crate::model::paragraph::Paragraph],
    next: usize,
) -> Option<InlineHeadingBoundary> {
    use crate::model::{control::Control, page::ColumnType, paragraph::LineSeg, shape::TextWrap};
    let column_count = |para: &crate::model::paragraph::Paragraph| {
        para.controls.iter().find_map(|control| match control {
            Control::ColumnDef(def) if def.column_type == ColumnType::Normal => {
                Some(def.column_count.max(1))
            }
            _ => None,
        })
    };
    let next_count = column_count(paragraphs.get(next)?)?;
    let previous = paragraphs[..next]
        .iter()
        .rposition(|para| column_count(para).is_some())?;
    let host = &paragraphs[previous];
    if next_count > 1
        && next == previous + 1
        && column_count(host) == Some(1)
        && host.text.trim().is_empty()
        && crate::renderer::para_has_no_stored_line_segs(host)
        && host.controls.iter().all(|c| {
            matches!(
                c,
                Control::SectionDef(_) | Control::ColumnDef(_) | Control::Table(_)
            )
        })
    {
        let mut tables = host.controls.iter().filter_map(|control| match control {
            Control::Table(t) => Some(t),
            _ => None,
        });
        if let (Some(t), None) = (tables.next(), tables.next()) {
            let c = &t.common;
            if !c.treat_as_char
                && c.text_wrap == TextWrap::TopAndBottom
                && c.vert_rel_to == crate::model::shape::VertRelTo::Para
                && c.vert_align == crate::model::shape::VertAlign::Top
                && c.vertical_offset == 0
                && t.caption.is_none()
                && c.height > 0
            {
                let height = i32::try_from(c.height)
                    .ok()?
                    .saturating_add(i32::from(t.outer_margin_top))
                    .saturating_add(i32::from(t.outer_margin_bottom));
                return Some(InlineHeadingBoundary::BlockTable(height));
            }
        }
    }
    let is_heading = |index: usize| {
        let host = &paragraphs[index];
        column_count(host).is_some_and(|count| count > 1)
            && host.text.trim().is_empty()
            && matches!(host.line_segs.as_slice(), [line]
                if line.line_height > 0 && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
            && host
                .controls
                .iter()
                .filter(|control| matches!(control, Control::Table(_)))
                .count()
                == 1
            && host.controls.iter().all(|control| match control {
                Control::Table(table) => table.common.treat_as_char && table.caption.is_none(),
                Control::SectionDef(_) | Control::ColumnDef(_) => true,
                _ => false,
            })
    };
    let notice = |zone: &[crate::model::paragraph::Paragraph]| {
        zone.iter().any(|para| !para.text.trim().is_empty())
            && zone.iter().all(|para| {
                para.controls.iter().all(|control| match control {
                    Control::ColumnDef(_) => true,
                    Control::Shape(shape) => {
                        let common = shape.common();
                        !common.treat_as_char
                            && matches!(
                                common.text_wrap,
                                TextWrap::BehindText | TextWrap::InFrontOfText
                            )
                    }
                    _ => false,
                })
            })
    };
    if next_count == 1 && previous + 1 == next && is_heading(previous) {
        let end = next
            + 1
            + paragraphs[next + 1..]
                .iter()
                .position(|para| column_count(para).is_some())?;
        if column_count(&paragraphs[end]).is_some_and(|count| count > 1)
            && notice(&paragraphs[next..end])
        {
            return Some(InlineHeadingBoundary::Heading);
        }
    } else if next_count > 1
        && column_count(&paragraphs[previous]) == Some(1)
        && previous.checked_sub(1).is_some_and(is_heading)
        && notice(&paragraphs[previous..next])
    {
        return Some(InlineHeadingBoundary::Notice);
    } else if next_count > 1
        && column_count(&paragraphs[previous]).is_some_and(|count| count > 1)
        && paragraphs[next].column_type == crate::model::paragraph::ColumnBreakType::MultiColumn
        && paragraphs[previous..next].iter().all(|para| {
            !para.stored_text_partition_is_dirty()
                && !para.cell_format_vpos_dirty
                && !para.line_segs.is_empty()
                && para.line_segs.iter().all(|line| {
                    line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                        && line.vertical_pos >= 0
                        && line.line_height > 0
                })
        })
    {
        return Some(InlineHeadingBoundary::StackedColumns);
    }
    None
}

/// 같은 쪽에 놓인 구역 항목의 저장 줄 끝(vpos + 줄 높이) 중 가장 낮은 값.
/// 이어진 문단 조각은 이 쪽에 놓인 줄만 본다. 나뉜 표처럼 줄로 범위를
/// 나타낼 수 없는 항목이 있으면 판단하지 않는다.
pub(crate) fn stored_zone_line_bottom_hu<'a>(
    items: impl IntoIterator<Item = &'a pagination::PageItem>,
    paragraphs: &[crate::model::paragraph::Paragraph],
) -> Option<i32> {
    use pagination::PageItem;
    let mut bottom: Option<i32> = None;
    for item in items {
        let (para_index, lines) = match item {
            PageItem::FullParagraph { para_index } | PageItem::Table { para_index, .. } => {
                (*para_index, 0..usize::MAX)
            }
            PageItem::PartialParagraph {
                para_index,
                start_line,
                end_line,
                ..
            } => (*para_index, *start_line..*end_line),
            PageItem::Shape { .. } => continue,
            _ => return None,
        };
        let para = paragraphs.get(para_index)?;
        for line in para
            .line_segs
            .iter()
            .skip(lines.start)
            .take(lines.end.saturating_sub(lines.start))
        {
            let end = line.vertical_pos.checked_add(line.line_height)?;
            bottom = Some(bottom.map_or(end, |value| value.max(end)));
        }
    }
    bottom
}

/// 개체와 문단 묶음 제약이 없는 일반 단 사이에서만 실제 첫 줄 높이로 수용한다.
pub(crate) fn plain_text_column_zone(
    paragraphs: &[crate::model::paragraph::Paragraph],
    start: usize,
    closing_column_type: Option<crate::model::page::ColumnType>,
    styles: &style_resolver::ResolvedStyleSet,
) -> bool {
    // 닫히는 배분·평행 밴드도 기존 여유를 예약해야 다음 소제목이 실제 배치에서 넘치지 않는다.
    if closing_column_type != Some(crate::model::page::ColumnType::Normal)
        || declared_column_type_at(paragraphs, start)
            != Some(crate::model::page::ColumnType::Normal)
    {
        return false;
    }
    paragraphs[start..]
        .iter()
        .enumerate()
        .take_while(|(offset, para)| {
            *offset == 0
                || (para.column_type != crate::model::paragraph::ColumnBreakType::MultiColumn
                    && !para
                        .controls
                        .iter()
                        .any(|ctrl| matches!(ctrl, crate::model::control::Control::ColumnDef(_))))
        })
        .all(|(_, para)| {
            para.controls.iter().all(|ctrl| {
                matches!(
                    ctrl,
                    crate::model::control::Control::ColumnDef(_)
                        | crate::model::control::Control::SectionDef(_)
                )
            }) && styles
                .para_styles
                .get(para.para_shape_id as usize)
                .is_some_and(|style| {
                    !style.keep_with_next && !style.keep_lines && !style.widow_orphan
                })
        })
}

/// 같은 쪽의 단일 단 뒤에는 구역에 저장된 단 사이 간격을 쓴다.
/// 구역 정보 없는 직접 호출과 다단 뒤의 전환은 기존 간격 계약을 유지한다.
pub(crate) fn solo_zone_pad_px(
    entering_solo: bool,
    prior_multicol: bool,
    section_spacing_hu: Option<i32>,
    dpi: f64,
) -> f64 {
    let spacing = section_spacing_hu
        .filter(|spacing| !prior_multicol && *spacing >= 0)
        .unwrap_or(if entering_solo && prior_multicol {
            1500
        } else {
            1200
        });
    hwpunit_to_px(spacing, dpi)
}

/// 단일 단과 일반 다단이 같은 가로 간격을 공유하면 새 영역의 세로 간격은 구역 속성이다.
/// #9312의 독립 한컴 출력에서 sameGap 변경은 y에 영향이 없고 spaceColumns만 영향이 있다.
pub(crate) fn shared_column_transition_gap_px(
    previous_single: bool,
    previous_design_px: f64,
    next: &crate::model::paragraph::Paragraph,
    section_spacing_hu: Option<i32>,
    dpi: f64,
) -> Option<f64> {
    let gap = section_spacing_hu.filter(|&gap| gap >= 0)?;
    if !previous_single || previous_design_px <= 0.0 {
        return None;
    }
    next.controls
        .iter()
        .any(|control| {
            matches!(control, crate::model::control::Control::ColumnDef(cd) if cd.column_count > 1
            && cd.column_type == crate::model::page::ColumnType::Normal
            && (hwpunit_to_px(cd.spacing as i32, dpi) - previous_design_px).abs() < 1e-6)
        })
        .then(|| hwpunit_to_px(gap, dpi))
}

/// 명시 단나누기가 다단에서 다음 다단 밴드를 시작할 때 저장 한 줄 간격.
pub(crate) fn multicol_band_break_pad_px(dpi: f64) -> f64 {
    hwpunit_to_px(1500, dpi)
}

/// 큰 디자인 간격의 한 줄 표 헤더 앞뒤에 나누어 예약할 직전 제목의 줄간격.
pub(crate) fn solo_header_gap_half_px(
    title: &crate::model::paragraph::Paragraph,
    header: &crate::model::paragraph::Paragraph,
    dpi: f64,
) -> Option<f64> {
    use crate::model::control::Control;
    if title.line_segs.len() != 1
        || title.text.trim().is_empty()
        || header.line_segs.len() != 1
        || !title.controls.iter().any(|control| {
            matches!(control, Control::ColumnDef(cd) if cd.column_count.max(1) <= 1 && cd.spacing <= 283)
        })
        || title.controls.iter().any(|control| matches!(control, Control::Table(_)))
        || !header.controls.iter().any(|control| {
            matches!(control, Control::ColumnDef(cd) if cd.column_count.max(1) <= 1 && cd.spacing > 283)
        })
        || !header.controls.iter().any(|control| {
            matches!(control, Control::Table(table) if table.common.treat_as_char
                && matches!(table.common.text_wrap, crate::model::shape::TextWrap::TopAndBottom))
        })
    {
        return None;
    }
    let spacing = title.line_segs.first()?.line_spacing;
    (spacing > 0).then(|| hwpunit_to_px(spacing, dpi) / 2.0)
}

/// 저장 한 줄 소제목에서 다단 본문으로 넘어갈 때 본문 두 줄 진행을 확보한다.
/// 제목에서 이미 소비한 줄 상자와 별도로 더할 디자인 간격은 예약에서 제외한다.
pub(crate) fn solo_title_exit_pad_px(
    title: &crate::model::paragraph::Paragraph,
    body: &crate::model::paragraph::Paragraph,
    title_design_px: f64,
    body_design_px: f64,
    dpi: f64,
) -> Option<f64> {
    use crate::model::control::Control;
    if title.line_segs.len() != 1
        || !title.text.trim_start().starts_with('<')
        || !title.controls.iter().any(|control| {
            matches!(control, Control::ColumnDef(cd) if cd.column_count.max(1) <= 1 && cd.spacing <= 283)
        })
        || !body.controls.iter().any(|control| {
            matches!(control, Control::ColumnDef(cd) if cd.column_count.max(1) > 1)
        })
    {
        return None;
    }
    let title_line = title.line_segs.first()?;
    let body_line = body.line_segs.first()?;
    let title_advance = title_line
        .line_height
        .saturating_add(title_line.line_spacing);
    let body_advance = body_line.line_height.saturating_add(body_line.line_spacing);
    if title_advance <= 0 || body_advance <= 0 {
        return None;
    }
    Some(
        (2.0 * hwpunit_to_px(body_advance, dpi)
            - hwpunit_to_px(title_advance, dpi)
            - title_design_px / 2.0
            - body_design_px / 2.0)
            .max(0.0),
    )
}

/// 일반 텍스트 영역 끝의 줄 수와 후행 간격을 같은 확정 구성에서 읽는다.
/// 저장 줄이 없으면 수용과 배치가 공유하는 재조판 결과만 근거로 사용한다.
/// 개체·편집 중인 줄·배치용 채움 줄은 영역 간격을 줄일 근거가 아니다.
pub(crate) fn closing_text_zone_line_metrics(
    paragraph: &crate::model::paragraph::Paragraph,
    computed: Option<&composer::ComposedParagraph>,
    dpi: f64,
) -> Option<(usize, f64)> {
    if !paragraph.controls.is_empty() {
        return None;
    }
    if para_has_no_stored_line_segs(paragraph) {
        if paragraph.stored_text_partition_is_dirty()
            || paragraph.cell_format_vpos_dirty
            || paragraph.layout_only_fill_lines > 0
        {
            return None;
        }
        let computed = computed?;
        let last = computed.lines.last()?;
        (last.line_height > 0 && last.line_spacing >= 0)
            .then_some((computed.lines.len(), hwpunit_to_px(last.line_spacing, dpi)))
    } else {
        let last = paragraph.line_segs.last()?;
        Some((
            paragraph.line_segs.len(),
            hwpunit_to_px(last.line_spacing, dpi),
        ))
    }
}

/// 줄 높이가 개체 상자를 품는, 글자처럼 취급한 그림·도형.
fn control_is_inline_drawing(control: &crate::model::control::Control) -> bool {
    use crate::model::control::Control;
    match control {
        Control::Picture(picture) => picture.common.treat_as_char,
        Control::Shape(shape) => shape.common().treat_as_char,
        _ => false,
    }
}

/// 단일 단 구간의 확정 텍스트 끝에서 다음 구간 간격과 중복되는 후행 줄간격.
/// 구조 제어만 가진 빈 줄과 글자처럼 취급한 그림·도형 줄도 줄 상자는 보존하며,
/// 떠 있는 개체·부분 문단·재조판 줄은 제외한다.
pub(crate) fn solo_zone_trailing_spacing_px(
    items: &[pagination::PageItem],
    paragraphs: &[crate::model::paragraph::Paragraph],
    column_count: usize,
    dpi: f64,
) -> f64 {
    use crate::model::control::Control;
    if column_count != 1 {
        return 0.0;
    }
    // 여러 칸 본문 표 한 줄로 닫힌 구간도 표 줄 뒤의 줄간격은 다음 구간 간격과 겹친다(문서 이슈
    // #565 88쪽: 34012 + 간격 1134, 줄간격 1020 은 세지 않는다). 한 칸 띠 표는 따로 예약한다.
    if let Some(pagination::PageItem::Table {
        para_index,
        control_index,
    }) = items.last()
    {
        let Some(para) = paragraphs.get(*para_index) else {
            return 0.0;
        };
        let closes_with_body_table = para.text.trim().is_empty()
            && !para.stored_text_partition_is_dirty()
            && matches!(para.controls.get(*control_index), Some(Control::Table(table))
                if table.common.treat_as_char && !is_header_band_table(table));
        return match para.line_segs.as_slice() {
            [line] if closes_with_body_table && line.line_height > 0 && line.line_spacing > 0 => {
                hwpunit_to_px(line.line_spacing, dpi)
            }
            _ => 0.0,
        };
    }
    // 글자처럼 취급한 개체는 자기 문단 뒤에 별도 항목으로 놓인다. 그 줄의 소유자는 문단이다.
    let inline_objects = items
        .iter()
        .rev()
        .take_while(|item| {
            matches!(item, pagination::PageItem::Shape { para_index, control_index }
                if paragraphs
                    .get(*para_index)
                    .and_then(|para| para.controls.get(*control_index))
                    .is_some_and(control_is_inline_drawing))
        })
        .count();
    let Some(pagination::PageItem::FullParagraph { para_index }) =
        items[..items.len() - inline_objects].last()
    else {
        return 0.0;
    };
    let owns_inline_objects = items[items.len() - inline_objects..].iter().all(
        |item| matches!(item, pagination::PageItem::Shape { para_index: owner, .. } if owner == para_index),
    );
    let Some(para) = paragraphs.get(*para_index).filter(|_| owns_inline_objects) else {
        return 0.0;
    };
    if para.stored_text_partition_is_dirty()
        || para.layout_only_fill_lines > 0
        || para.controls.iter().any(|control| {
            matches!(
                control,
                Control::Table(_)
                    | Control::Shape(_)
                    | Control::Picture(_)
                    | Control::Equation(_)
                    | Control::Form(_)
                    | Control::Unknown(_)
            ) && !control_is_inline_drawing(control)
        })
        || (para.text.trim_start().starts_with('<')
            && para.controls.iter().any(|control| {
                matches!(control, Control::ColumnDef(cd)
                    if cd.column_count.max(1) <= 1 && cd.spacing <= 283)
            }))
    {
        return 0.0;
    }
    para.line_segs
        .last()
        .filter(|line| line.line_height > 0 && line.line_spacing > 0)
        .map_or(0.0, |line| hwpunit_to_px(line.line_spacing, dpi))
}

/// 같은 저장 줄을 끝으로 갖는 다단에서 빈 마지막 문단의 추가 줄간격.
/// 글자가 있는 다른 단의 줄 상자는 유지하고, 빈 단의 뒤쪽 여백만 다음 구역에서 제외한다.
pub(crate) fn parallel_blank_tail_spacing_excess_px(
    columns: &[pagination::ColumnContent],
    paragraphs: &[crate::model::paragraph::Paragraph],
    dpi: f64,
) -> f64 {
    let Some(last_col) = columns.last() else {
        return 0.0;
    };
    if last_col
        .zone_layout
        .as_ref()
        .is_none_or(|layout| layout.column_areas.len() < 2)
    {
        return 0.0;
    }
    let mut visible = Vec::new();
    let mut blank = Vec::new();
    for col in columns
        .iter()
        .rev()
        .take_while(|col| (col.zone_y_offset - last_col.zone_y_offset).abs() < 0.1)
    {
        let Some(pagination::PageItem::FullParagraph { para_index }) = col.items.last() else {
            continue;
        };
        let Some(para) = paragraphs.get(*para_index) else {
            continue;
        };
        let Some(line) = para.line_segs.last() else {
            continue;
        };
        let key = (line.vertical_pos, line.line_height);
        if para.text.trim().is_empty() && para.controls.is_empty() {
            blank.push((key, line.line_spacing));
        } else if !para.text.trim().is_empty() {
            visible.push((key, line.line_spacing));
        }
    }
    let excess_hu = blank
        .iter()
        .flat_map(|(blank_key, blank_spacing)| {
            visible
                .iter()
                .filter(move |(visible_key, _)| visible_key == blank_key)
                .map(move |(_, visible_spacing)| blank_spacing - visible_spacing)
        })
        .max()
        .unwrap_or(0)
        .max(0);
    hwpunit_to_px(excess_hu, dpi)
}

/// 영역을 닫는 한 칸짜리 띠 표인가. 여러 칸 표는 띠가 아니라 본문이라 저장 줄이 소비한 높이와
/// 구역의 단 사이 간격만 남긴다(문서 이슈 #565 88쪽: 20행 표 아래 593.3 + 1134HU = 608.4px).
pub(crate) fn is_header_band_table(table: &crate::model::table::Table) -> bool {
    table.common.treat_as_char
        && matches!(
            table.common.text_wrap,
            crate::model::shape::TextWrap::TopAndBottom
        )
        && table.row_count <= 1
        && table.col_count <= 1
}

/// 한 줄 표 헤더 뒤의 예약 높이. 아래 바깥여백은 저장 줄에서 이미 소비했다.
pub(crate) fn single_tac_header_tail_px(table_height_hu: u32, margin_top_hu: i16, dpi: f64) -> f64 {
    (hwpunit_to_px(table_height_hu.min(i32::MAX as u32) as i32, dpi)
        + hwpunit_to_px(i32::from(margin_top_hu), dpi))
    .max(0.0)
}

/// 저장 줄을 먼저 소비한 헤더 띠 뒤의 잔여 높이.
/// 표 본체와 아래 여백은 남고, 선행 줄의 마지막 줄간격 절반은 이미 소비됐다.
pub(crate) fn partial_tac_header_tail_px(
    table_height_hu: u32,
    margin_bottom_hu: i16,
    line_spacing_hu: i32,
    dpi: f64,
) -> f64 {
    (hwpunit_to_px(table_height_hu.min(i32::MAX as u32) as i32, dpi)
        + hwpunit_to_px(i32::from(margin_bottom_hu), dpi)
        - hwpunit_to_px(line_spacing_hu, dpi) / 2.0)
        .max(0.0)
}

/// 픽셀을 HWPUNIT으로 변환
#[inline]
pub fn px_to_hwpunit(px: f64, dpi: f64) -> i32 {
    physical_units::px_to_hwpunit(px, dpi)
}

/// TAC(글자처럼 취급) 표 한 칸의 유효 높이 — 저장된 line_seg 높이와 실측 표 높이 중
/// 큰 쪽을 쓴다.
///
/// [#4627] 같은 식(`seg_lh.max(mt_h)`)이 `typeset.rs`(레이아웃 확정)와
/// `pagination/engine.rs`(`RHWP_USE_PAGINATOR=1` 대안 경로)에 각각 따로 있었다 —
/// 표 높이가 페이지 경계를 정하므로 두 사본이 갈리면 쪽수가 움직인다. 두 소비자
/// 모두 이 함수를 불러 사본을 없앤다(행동 변경 없음, 순수 NFC).
#[inline]
pub fn tac_table_effective_height(seg_lh: f64, mt_h: f64) -> f64 {
    seg_lh.max(mt_h)
}

/// [Task #1745] 텍스트 혼합 anchor 문단의 Square wrap 표 우측 wrap 띠 (cs, sw) HU 도출.
///
/// Square wrap(어울림) 표가 텍스트 문단(예: 별표 제목)에 anchor 되면 anchor 문단의
/// 첫 LINE_SEG 는 전폭 텍스트 줄(cs=0)이라 wrap 띠를 인코딩하지 않는다. 이때 표
/// geometry(가로 오프셋 + 바깥여백 좌 + 폭 + 바깥여백 우)로 띠 시작 cs 를 계산하고,
/// 띠 폭은 전폭 줄 너비에서 뺀 나머지로 잡는다 (한글 저장 LINE_SEG 와 정확 일치 —
/// samples/task1745 cs=45568=45002+283×2, sw=2620=48188−45568).
///
/// 기존 케이스(표 단독 anchor — 첫 LINE_SEG 가 이미 띠, cs>0)나 텍스트 없는 anchor,
/// 좌측 정렬이 아닌 표, 띠 폭이 남지 않는 표는 None (기존 경로 유지).
pub(crate) fn text_anchor_square_table_strip(
    para: &crate::model::paragraph::Paragraph,
) -> Option<(i32, i32)> {
    let first = para.line_segs.first()?;
    if first.column_start != 0 {
        return None;
    }
    let full_sw = first.segment_width;
    if full_sw <= 0 {
        return None;
    }
    let has_real_text = para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}');
    if !has_real_text {
        return None;
    }
    let cm = para.controls.iter().find_map(|c| match c {
        crate::model::control::Control::Table(t)
            if !t.common.treat_as_char
                && matches!(t.common.text_wrap, crate::model::shape::TextWrap::Square)
                && matches!(t.common.horz_align, crate::model::shape::HorzAlign::Left) =>
        {
            Some(&t.common)
        }
        _ => None,
    })?;
    let strip_cs = cm.horizontal_offset as i32
        + cm.margin.left as i32
        + cm.width as i32
        + cm.margin.right as i32;
    let strip_sw = full_sw - strip_cs;
    (strip_cs > 0 && strip_sw > 0).then_some((strip_cs, strip_sw))
}

/// 문단 기준 어울림 표의 왼쪽 바깥 경계(단 좌표 HU). 표 왼쪽 띠의 저장 줄은 여기서 끝난다.
///
/// 문단 기준 가로 오프셋은 host 첫 줄의 시작(`column_start`)에서 잰다. 한/글은 표 왼쪽에
/// 남은 띠에 뒤 문단을 놓을 때 각 줄의 `column_start + segment_width`를 이 경계에 맞춰
/// 저장한다(07362 46쪽: host cs 1000 + 오프셋 1606 = 2606, 뒤 문단 cs 1000/sw 1606과
/// cs 0/sw 2606). 문단마다 들여쓰기가 달라 줄 시작은 다르지만 띠의 끝은 같다.
pub(crate) fn square_table_left_lane_end(host: &crate::model::paragraph::Paragraph) -> Option<i32> {
    use crate::model::{
        control::Control,
        paragraph::LineSeg,
        shape::{HorzAlign, HorzRelTo, TextWrap},
    };
    let mut tables = host.controls.iter().filter_map(|control| match control {
        Control::Table(table)
            if !table.common.treat_as_char && table.common.text_wrap == TextWrap::Square =>
        {
            Some(table.as_ref())
        }
        _ => None,
    });
    let table = tables.next()?;
    let first = host.line_segs.first()?;
    if tables.next().is_some()
        || !matches!(
            table.common.horz_rel_to,
            HorzRelTo::Para | HorzRelTo::Column
        )
        || table.common.horz_align != HorzAlign::Left
        || host.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
    {
        return None;
    }
    let offset = crate::renderer::float_placement::signed_hwpunit(table.common.horizontal_offset);
    // 단 기준 오프셋은 단 시작에서 바깥 여백 상자의 왼쪽 변까지의 거리다.
    // 문단 기준의 기존 저장 줄 계약은 host 시작 및 왼쪽 여백을 함께 소비한다.
    let end = if table.common.horz_rel_to == HorzRelTo::Column {
        offset
    } else {
        first
            .column_start
            .checked_add(offset)?
            .checked_sub(i32::from(table.outer_margin_left))?
    };
    (end > 0).then_some(end)
}

/// 뒤 문단의 저장 줄이 모두 표 왼쪽 띠 안에서 그 띠의 끝에 맞춰 끝나는가.
pub(crate) fn stored_rows_end_at_square_left_lane(
    para: &crate::model::paragraph::Paragraph,
    lane_end: i32,
) -> bool {
    !para.line_segs.is_empty()
        && !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && para.line_segs.iter().all(|seg| {
            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && seg.segment_width > 0
                && seg.column_start >= 0
                && seg.column_start.checked_add(seg.segment_width) == Some(lane_end)
        })
}

/// 글자 있는 host 의 어울림 표 왼쪽 띠를 뒤 문단의 저장 줄로 복원한다.
///
/// host 저장 줄은 표 위 전폭 글줄이라 띠를 인코딩하지 않는다. 뒤 문단의 첫 저장 줄이 표
/// 왼쪽 바깥 경계에서 끝날 때만 그 줄의 (cs, sw)를 띠로 쓴다.
pub(crate) fn text_anchor_square_table_left_strip(
    host: &crate::model::paragraph::Paragraph,
    next: Option<&crate::model::paragraph::Paragraph>,
) -> Option<(i32, i32)> {
    let lane_end = square_table_left_lane_end(host)?;
    let next = next?;
    if !next.controls.is_empty() || !stored_rows_end_at_square_left_lane(next, lane_end) {
        return None;
    }
    let first = next.line_segs.first()?;
    Some((first.column_start, first.segment_width))
}

/// 빈 호스트 문단의 우측 Square 표가 남긴 좌측 본문 띠를 복원한다.
///
/// 한글은 표를 실제 수평 오프셋에 두면서 호스트 문단에는 전폭 LINE_SEG만 저장할 수
/// 있다. 이 경우 다음 문단의 `cs=0, sw=horizontal_offset`가 표 왼쪽 띠를 직접
/// 가리킨다. 호스트에 가시 텍스트가 있으면 기존 `text_anchor_square_table_strip`이
/// 담당하므로, 이 함수는 빈 호스트와 우측으로 밀린 표에만 한정한다.
pub(crate) fn empty_host_square_table_left_strip(
    para: &crate::model::paragraph::Paragraph,
    column_width_hu: i32,
) -> Option<(i32, i32)> {
    let first = para.line_segs.first()?;
    if first.column_start != 0
        || (first.segment_width as i32 - column_width_hu).abs() >= 3000
        || para
            .text
            .chars()
            .any(|ch| ch > '\u{001F}' && ch != '\u{FFFC}' && !ch.is_whitespace())
    {
        return None;
    }

    let left_width = para.controls.iter().find_map(|control| match control {
        crate::model::control::Control::Table(table)
            if !table.common.treat_as_char
                && matches!(
                    table.common.text_wrap,
                    crate::model::shape::TextWrap::Square
                )
                && matches!(
                    table.common.horz_align,
                    crate::model::shape::HorzAlign::Left
                ) =>
        {
            Some(table.common.horizontal_offset as i32)
        }
        _ => None,
    })?;

    (left_width > 0 && left_width < column_width_hu).then_some((0, left_width))
}

/// A full-width empty anchor does not itself describe the usable side lane.
/// Authenticate the successor against the object's complete outer width and
/// its vertical band before exposing the saved strip to composition and paint.
pub(crate) fn stored_empty_square_successor_strip(
    host: &crate::model::paragraph::Paragraph,
    next: Option<&crate::model::paragraph::Paragraph>,
    column_width_hu: i32,
) -> Option<(i32, i32)> {
    use crate::model::{
        control::Control,
        paragraph::LineSeg,
        shape::{HorzAlign, HorzRelTo, TextWrap, VertAlign, VertRelTo},
    };
    let [Control::Table(table)] = host.controls.as_slice() else {
        return None;
    };
    let [anchor] = host.line_segs.as_slice() else {
        return None;
    };
    let next = next?;
    let first = next.line_segs.first()?;
    if table.common.treat_as_char
        || table.common.text_wrap != TextWrap::Square
        || table.common.vert_rel_to != VertRelTo::Para
        || table.common.vert_align != VertAlign::Top
        || table.common.horz_align != HorzAlign::Left
        || !matches!(
            table.common.horz_rel_to,
            HorzRelTo::Para | HorzRelTo::Column
        )
        || !host.text.trim().is_empty()
        || !next.controls.is_empty()
        || host.stored_text_partition_is_dirty()
        || next.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || next.cell_format_vpos_dirty
        || anchor.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || anchor.column_start != 0
        || anchor.segment_width <= 0
        || anchor.segment_width > column_width_hu
        || first.segment_width <= 0
    {
        return None;
    }
    let object_right =
        crate::renderer::float_placement::signed_hwpunit(table.common.horizontal_offset)
            .checked_add(i32::try_from(table.common.width).ok()?)?
            .checked_add(i32::from(table.outer_margin_left))?
            .checked_add(i32::from(table.outer_margin_right))?;
    let top = anchor
        .vertical_pos
        .checked_add(crate::renderer::float_placement::signed_hwpunit(
            table.common.vertical_offset,
        ))?
        .checked_add(i32::from(table.outer_margin_top))?;
    let bottom = top
        .checked_add(i32::try_from(table.common.height).ok()?)?
        .checked_add(i32::from(table.outer_margin_bottom))?;
    (object_right > 0
        && object_right < column_width_hu
        && first.column_start == object_right
        && first.column_start.checked_add(first.segment_width) == Some(anchor.segment_width)
        && first.vertical_pos >= anchor.vertical_pos
        && first.vertical_pos < bottom
        && first
            .vertical_pos
            .checked_add(first.line_height)
            .is_some_and(|end| end > top))
    .then_some((first.column_start, first.segment_width))
}

/// 저장 LINE_SEG 가 없는 공백 host 문단을 글자 있는 host 와 같게 다룰지.
///
/// 한/글(웹기안기)은 저장 줄이 없는 host 를 다시 조판할 때 공백만 든 host 줄도 글자 있는
/// host 줄과 똑같이 놓는다(공백 7칸 host 와 "X" host 의 다음 문단 위치가 같다). 글자처럼
/// 취급하지 않는 표·그림 하나를 가진 host 에만 적용한다. 글앞·글뒤 개체는 흐름을 차지하지
/// 않아 함께 있어도 된다. 흐름 개체가 둘 이상인 공백 host(표 두 개를 공동 앵커로 둔 제목
/// 띠 등)는 기존 공백 host 경로에 남긴다. 세로 오프셋이 음수인 자리차지 개체도 기존 경로에
/// 남긴다(웹기안기: 공백 host·"X" host 모두 음수 오프셋 자리차지 표를 문단 위끝에 놓는다.
/// 글자 host 경로는 오프셋을 그대로 써 표를 쪽 위 밖으로 보낸다).
pub(crate) fn is_unstored_whitespace_object_host(
    para: &crate::model::paragraph::Paragraph,
) -> bool {
    use crate::model::control::Control;
    use crate::model::shape::TextWrap;
    if para
        .line_segs
        .iter()
        .any(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
        || !para
            .text
            .chars()
            .any(|ch| ch > '\u{001F}' && ch != '\u{FFFC}')
    {
        return false;
    }
    let mut flow_objects = 0usize;
    let mut table_or_picture = false;
    for control in &para.controls {
        let (common, is_table_or_picture) = match control {
            Control::Table(t) => (&t.common, true),
            Control::Picture(p) => (&p.common, true),
            Control::Shape(s) => (s.common(), false),
            _ => continue,
        };
        if common.treat_as_char
            || matches!(
                common.text_wrap,
                TextWrap::InFrontOfText | TextWrap::BehindText
            )
        {
            continue;
        }
        if matches!(common.text_wrap, TextWrap::TopAndBottom)
            && crate::renderer::float_placement::signed_hwpunit(common.vertical_offset) < 0
        {
            return false;
        }
        flow_objects += 1;
        table_or_picture |= is_table_or_picture;
    }
    flow_objects == 1 && table_or_picture
}

/// 저장 LINE_SEG 가 하나도 없고 가시 글자가 있는 문단인지. 저장 줄이 없으면 host 글자의
/// 띠·높이 증거가 없어 표 기하로 판단해야 한다(`no_lineseg_square_table_host_band`).
pub(crate) fn is_no_lineseg_visible_text_host(para: &crate::model::paragraph::Paragraph) -> bool {
    !para
        .line_segs
        .iter()
        .any(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
        && para
            .text
            .chars()
            .any(|ch| ch > '\u{001F}' && ch != '\u{FFFC}' && !ch.is_whitespace())
        || is_unstored_whitespace_object_host(para)
}

/// 저장 LINE_SEG 가 없는 host 의 글자가 Square 표 **아래**로 흐르는지.
///
/// 문단·단 기준 표가 단 폭을 채워 옆 띠가 없으면 host 글자는 표 아래로 간다. 쪽·종이
/// 기준 표는 host 흐름 밖의 절대 위치라(#7548) host 글자는 제자리에 남고, 표 상자와
/// 겹치는 뒤 줄만 배제 영역으로 피한다 — 저장 host 와 같은 순서(글자 → 표)를 쓴다.
/// typeset(표 앞/뒤 글자 분류)과 layout(host 줄 페인트 소유자)이 같은 판정을 쓴다.
pub(crate) fn no_lineseg_host_text_flows_below_square_table(
    para: &crate::model::paragraph::Paragraph,
    column_width_hu: i32,
) -> bool {
    use crate::model::shape::{TextWrap, VertRelTo};
    is_no_lineseg_visible_text_host(para)
        && !para.controls.iter().any(|control| {
            matches!(control, crate::model::control::Control::Table(t)
                if !t.common.treat_as_char
                    && matches!(t.common.text_wrap, TextWrap::Square)
                    && matches!(t.common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper))
        })
        && no_lineseg_square_table_host_band(para, column_width_hu).is_none()
}

/// 저장 LINE_SEG 가 없는 host 문단의 Square 표 옆 글자 띠 (cs, sw) HU 도출.
///
/// 저장 줄이 있으면 첫 줄의 `column_start`/`segment_width` 가 한글이 흘린 띠를 그대로
/// 인코딩하지만, 저장 줄이 없는 문서(기계 생성 서식)는 그 증거가 없다. 이때 띠는 표
/// 자신의 기하(가로 기준·정렬·오프셋·폭·바깥여백)와 글자 흐름 방향으로 정해진다.
/// typeset(흐름 전진)과 layout(host 글자 페인트)이 같은 띠를 써야 두 장부가 갈리지
/// 않는다.
///
/// 표 하나만 앵커하고 가시 글자가 있는 host 에 한정한다. 가운데 놓여 양쪽 띠가 모두
/// 넓은 형상이나 쪽/용지 기준 표는 기존 경로에 남긴다(None).
pub(crate) fn no_lineseg_square_table_host_band(
    para: &crate::model::paragraph::Paragraph,
    column_width_hu: i32,
) -> Option<(i32, i32)> {
    use crate::model::shape::{HorzAlign, HorzRelTo, TextFlow, TextWrap};
    const MIN_BAND_HU: i32 = 2000;

    if !is_no_lineseg_visible_text_host(para) || column_width_hu <= 0 {
        return None;
    }

    let is_square_float = |common: &crate::model::shape::CommonObjAttr| {
        !common.treat_as_char && matches!(common.text_wrap, TextWrap::Square)
    };
    let square_float_count = para
        .controls
        .iter()
        .filter(|control| match control {
            crate::model::control::Control::Table(t) => is_square_float(&t.common),
            crate::model::control::Control::Picture(p) => is_square_float(&p.common),
            crate::model::control::Control::Shape(s) => is_square_float(s.common()),
            _ => false,
        })
        .count();
    let common = para.controls.iter().find_map(|control| match control {
        crate::model::control::Control::Table(t) if is_square_float(&t.common) => Some(&t.common),
        _ => None,
    })?;
    if square_float_count != 1 || !matches!(common.horz_rel_to, HorzRelTo::Column | HorzRelTo::Para)
    {
        return None;
    }

    let width = common.width as i32;
    let offset = common.horizontal_offset as i32;
    let left = match common.horz_align {
        HorzAlign::Left => offset,
        HorzAlign::Right => column_width_hu - width - offset,
        _ => return None,
    };
    let obj_left = left - common.margin.left as i32;
    let obj_right = left + width + common.margin.right as i32;
    let left_gap = obj_left.clamp(0, column_width_hu);
    let right_gap = (column_width_hu - obj_right).clamp(0, column_width_hu);
    let left_band = (0, left_gap);
    let right_band = (obj_right.clamp(0, column_width_hu), right_gap);

    let band = match common.text_flow {
        TextFlow::LeftOnly => left_band,
        TextFlow::RightOnly => right_band,
        TextFlow::LargestOnly => {
            if left_gap >= right_gap {
                left_band
            } else {
                right_band
            }
        }
        // 양쪽 흐름은 한쪽 띠가 글자 하나도 못 들어갈 만큼 좁을 때만 한 띠로 본다.
        TextFlow::BothSides => {
            if right_gap < MIN_BAND_HU {
                left_band
            } else if left_gap < MIN_BAND_HU {
                right_band
            } else {
                return None;
            }
        }
    };
    (band.1 >= MIN_BAND_HU).then_some(band)
}

/// [#3314] 요청 face 의 굵기/폭 접미사를 벗긴 base family.
///
/// `"Noto Serif KR Black"` → `Some("Noto Serif KR")`, 접미사가 없으면 `None`.
/// 폴백 체인은 요청 face 바로 뒤에 이 base 를 끼워 넣는다 — 접미사 face 가
/// 미설치일 때 같은 family 의 base face 가 generic 체인(Batang 등)보다 먼저
/// 구제한다(1.hwpx: 한컴 NotoSerifKR vs rhwp Batang, 제목 잉크 −31%).
/// 요청 face 가 실존하면 체인 선두라 무영향. **렌더 경로 전용** — 측정 경로
/// (`text_measurement`)는 쓰지 않아 조판(쪽수)이 불변이다.
pub fn base_family_without_weight_suffix(font_family: &str) -> Option<String> {
    // 뒤에서부터 제거되는 토큰들. "Extra Bold" 처럼 두 토큰으로 쪼개진 경우를
    // 위해 수식 접두 토큰(extra/ultra/semi/demi)도 포함한다.
    const WEIGHT_TOKENS: &[&str] = &[
        "black",
        "heavy",
        "extrabold",
        "ultrabold",
        "semibold",
        "demibold",
        "bold",
        "medium",
        "regular",
        "normal",
        "extralight",
        "ultralight",
        "demilight",
        "light",
        "thin",
        "extra",
        "ultra",
        "semi",
        "demi",
    ];
    let mut tokens: Vec<&str> = font_family.split_whitespace().collect();
    let original_len = tokens.len();
    while tokens.len() > 1 {
        let last = tokens.last().expect("len > 1").to_ascii_lowercase();
        if WEIGHT_TOKENS.contains(&last.as_str()) {
            tokens.pop();
        } else {
            break;
        }
    }
    (tokens.len() < original_len).then(|| tokens.join(" "))
}

/// 같은 원본 SFNT에서 확인한 설치 이름만 제공한다.
/// 한양 계열 HFT와 HY 계열 TrueType은 별도 프로그램이며, 표시용 대체 체인과 구분한다.
fn installed_font_program_aliases(name: &str) -> &'static [&'static str] {
    match name {
        // 같은 SFNT의 name 1/4에는 굵기가 붙지만 fontdb는 name 16의
        // typographic family만 노출할 수 있다. name 6으로 같은 face를
        // 확인하지 않으면 설치된 원본 대신 문서의 HCR 대체를 선택한다.
        // 서로 다른 굵기나 KoPubWorld 프로그램을 이 별칭으로 합치지 않는다.
        "KoPub돋움체 Light" | "KoPubDotum Light" | "KoPub Dotum Light" => &["KoPubDotumLight"],
        "KoPub돋움체 Medium" | "KoPubDotum Medium" | "KoPub Dotum Medium" => {
            &["KoPubDotumMedium"]
        }
        "KoPub돋움체 Bold" | "KoPubDotum Bold" | "KoPub Dotum Bold" => &["KoPubDotumBold"],
        "KoPub바탕체 Light" | "KoPubBatang Light" | "KoPub Batang Light" => {
            &["KoPubBatangLight"]
        }
        "KoPub바탕체 Medium" | "KoPubBatang Medium" | "KoPub Batang Medium" => {
            &["KoPubBatangMedium"]
        }
        "KoPub바탕체 Bold" | "KoPubBatang Bold" | "KoPub Batang Bold" => &["KoPubBatangBold"],
        // World는 KoPub와 별도 SFNT다. 같은 파일의 전체 이름과 name 6만
        // 연결하며, 다른 굵기·기존 KoPub·별도 Pro 프로그램으로 대체하지 않는다.
        "KoPubWorld돋움체 Light" | "KoPubWorldDotum Light" | "KoPubWorld Dotum Light" => {
            &["KoPubWorldDotumLight"]
        }
        "KoPubWorld돋움체 Medium" | "KoPubWorldDotum Medium" | "KoPubWorld Dotum Medium" => {
            &["KoPubWorldDotumMedium"]
        }
        "KoPubWorld돋움체 Bold" | "KoPubWorldDotum Bold" | "KoPubWorld Dotum Bold" => {
            &["KoPubWorldDotumBold"]
        }
        "KoPubWorld바탕체 Light" | "KoPubWorldBatang Light" | "KoPubWorld Batang Light" => {
            &["KoPubWorldBatangLight"]
        }
        "KoPubWorld바탕체 Medium" | "KoPubWorldBatang Medium" | "KoPubWorld Batang Medium" => {
            &["KoPubWorldBatangMedium"]
        }
        "KoPubWorld바탕체 Bold" | "KoPubWorldBatang Bold" | "KoPubWorld Batang Bold" => {
            &["KoPubWorldBatangBold"]
        }
        "나눔고딕" => &["NanumGothic"],
        "NanumGothic" => &["나눔고딕"],
        "한컴바탕" => &["Haansoft Batang"],
        "함초롬바탕" => &["HCR Batang"],
        "함초롬돋움" => &["HCR Dotum"],
        "맑은 고딕" => &["Malgun Gothic"],
        "바탕" => &["Batang"],
        "바탕체" => &["BatangChe"],
        "돋움" => &["Dotum"],
        "돋움체" => &["DotumChe"],
        "굴림" => &["Gulim"],
        "굴림체" => &["GulimChe"],
        "궁서" => &["Gungsuh"],
        "궁서체" => &["GungsuhChe"],
        "HY신명조" => &["HYSinMyeongJo", "HYSinMyeongJo-Medium"],
        // 원본 HFT 분할 프로그램의 name 1/4에 있는 같은 파일의 영문 이름이다.
        // H2GTRM 등 별도 HY TTF를 원본의 설치 별칭으로 인증하지 않는다.
        "한양중고딕" => &["HY Junggothic"],
        "한양신명조" => &["HY Sinmyeongjo"],
        "한양견고딕" => &["HY Gyeongothic"],
        "한양견명조" => &["HY Gyeonmyeongjo"],
        "한양그래픽" => &["HY Graphic"],
        "한양궁서" => &["HY Gungseo"],
        "HY중고딕" => &["HYGothic", "HYGothic-Medium"],
        "HY견고딕" => &["HYGothic-Extra"],
        "HY견명조" => &["HYMyeongJo-Extra"],
        "HY헤드라인M" => &["HYHeadLine", "HYHeadLine-Medium"],
        "HY그래픽M" => &["HYGraphic", "HYGraphic-Medium"],
        "휴먼명조" => &["HumanMyeongJo"],
        "한컴 고딕" => &["Hancom Gothic", "Hancom Gothic Regular"],
        "한컴 윤고딕 240" => &["Haan YGodic 240"],
        "한컴 윤고딕 250" => &["Haan YGodic 250"],
        _ => &[],
    }
}

pub(crate) fn installed_render_font_aliases(font_family: &str) -> &'static [&'static str] {
    match font_family {
        // Native supply identifies the exact program by PostScript name. CSS
        // family lookup (including svg2pdf) uses name ID 1 of the same face.
        "NotoSerifKRExtraLight-Regular" => &["Noto Serif KR ExtraLight"],
        "NotoSerifCJKkr-Regular" => &["Noto Serif CJK KR"],
        // 같은 gulim.TTC의 face 2도 한국어/영문 family 이름이 공존한다.
        // 이 별칭이 빠지면 Native는 설치된 돋움 대신 맑은 고딕을 선택한다.
        "돋움" => &["Dotum"],
        "Dotum" => &["돋움"],
        // gulim.TTC collection face 3의 name ID 1은 같은 프로그램을
        // 한국어 '돋움체'와 영문 'DotumChe'로 등록한다. 영문 이름만 노출하는
        // Native fontdb에서도 원 face를 선언 glyph 대체보다 먼저 공급한다.
        "돋움체" => &["DotumChe"],
        "DotumChe" => &["돋움체"],
        "나눔고딕" => &["NanumGothic"],
        "NanumGothic" => &["나눔고딕"],
        "한컴바탕" => &["Haansoft Batang"],
        // 같은 SFNT의 PostScript 이름(name 6)과 실제 family 이름(name 1)이다.
        "HCRBatang" => &["HCR Batang"],
        "HCRDotum" => &["HCR Dotum"],
        // 공식 설치 글꼴의 한국어 이름과 영문 family 이름을 함께 조회한다.
        "굴림" => &["Gulim"],
        "굴림체" => &["GulimChe"],
        "바탕" => &["Batang"],
        "바탕체" => &["BatangChe"],
        // [#6171] 이름 셋 중 `HYGothic` 만 Windows 에서 해석된다. headless Chrome
        // 통제 실측(`'X',serif` 를 없는 글꼴 기준선과 픽셀 차분):
        // `HY중고딕` 0px · `HYGothic-Medium` 0px · **`HYGothic` 3,287px**.
        // DirectWrite 가 영문 family 끝의 스타일 접미사를 떼어 family 를 구성하기
        // 때문이다 — `-Medium` 은 떼어지므로 원문 이름이 남지 않고, 한국어 이름도 그
        // family 로 이관되지 않아 같이 실패한다. 아래 견고딕/견명조의 `-Extra` 는
        // 스타일 토큰이 아니라 안 떼어져 원문 그대로 잡히는 것이라 이 arm 과 다르다
        // (`H2GTRM`/`H2GTRE` 의 name 테이블 구조는 동일한데 결과만 갈린다).
        // `HYGothic` 이 실제로 `H2GTRM.TTF` 임은 Chrome 렌더 ↔ TTF 직접 렌더의 잉크
        // IoU 0.724 로 확인했다(대조군 `H2GTRE.TTF` 는 0.405).
        // 이 arm 이 없으면 3146683 1쪽 `『별표 7』`의 `『`(중고딕 run)만 Malgun 으로
        // 떨어져 뒤 글자와의 틈이 8.88pt 가 된다 — 한글 오라클 2.50pt, rhwp PDF 2.38pt.
        // (체인에서 이 이름만 뺀 통제 렌더로 잰 값. 이 arm 을 넣으면 2.25pt.)
        "한양중고딕" => &[
            "HY Junggothic",
            "HY중고딕",
            "HYGothic",
            "HYGothic-Medium",
            "HCR Dotum",
            "함초롬돋움",
        ],
        "HY중고딕" => &[
            "HYGothic",
            "HYGothic-Medium",
            "HCR Dotum",
            "함초롬돋움",
            "Malgun Gothic",
        ],
        // [#6171] 원본 HFT가 없을 때 HY 견고딕/견명조를 표시용 대체로 사용한다.
        // 서로 다른 원본을 같은 설치 face로 인증하는 별칭은 아니다. 이 arm이 없으면
        // 체인이 `'한양견고딕'` 하나 뒤에 바로 generic(=Malgun Gothic)으로 떨어져,
        // `HY견고딕`이 설치된 호스트에서도 Malgun Regular 로 그려진다 — 3146683 1쪽
        // `『별표 7』`의 `별표` 획이 견고딕(Extra)보다 가늘어지는 원인.
        // Windows 글꼴 레지스트리 실측: `HY견고딕`=H2GTRE.TTF(family `HYGothic-Extra`),
        // `HY견명조`=H2MJRE.TTF(family `HYMyeongJo-Extra`).
        // 첫 영문 이름만 원본 HFT의 이름이다. 그 뒤 HY·HCR은 결측 표시용
        // 대체 후보이며 installed_font_program_aliases의 원본 신원에 포함하지 않는다.
        "한양견고딕" => &[
            "HY Gyeongothic",
            "HY견고딕",
            "HYGothic-Extra",
            "HCR Dotum",
            "함초롬돋움",
        ],
        "한양견명조" => &[
            "HY Gyeonmyeongjo",
            "HY견명조",
            "HYMyeongJo-Extra",
            "HCR Batang",
            "함초롬바탕",
        ],
        // 원본 HFT의 영문 이름은 `HY Sinmyeongjo`다. 뒤의 HY 계열은 원본 부재 시
        // 표시용 대체이며, 원본 local()/embed의 같은 파일 이름으로 등록하지 않는다.
        // [#6263] H2MJSM.TTF 대체가 필요한 경우 이름 순서도 중요하다.
        // 이 파일의 name 테이블은 family(ko) `HY신명조`,
        // family(en) `HYSinMyeongJo-Medium` 인데, headless Chrome 실측으로는 **둘 다
        // 매칭되지 않고** 스타일 접미사를 뗀 `HYSinMyeongJo` 만 잡힌다(각각 serif 로
        // 떨어지는 것을 통제 SVG 로 확인). 그래서 실제로 해석되는 이름을 앞에 둔다.
        // 형제 항목과 다른 점이라 주의 — `HY견고딕`·`HYGothic-Extra` 는 둘 다 잡힌다.
        "한양신명조" => &[
            "HY Sinmyeongjo",
            "HYSinMyeongJo",
            "HY신명조",
            "HYSinMyeongJo-Medium",
        ],
        "한양그래픽" => &["HY Graphic"],
        "한양궁서" => &["HY Gungseo"],
        // [#6263] 같은 접미사 절단 규칙의 나머지 한컴 face 다. 문서가 한국어 이름을
        // 그대로 들고 있는데 Windows 는 그 이름으로 face 를 못 찾는다. 위 `한양신명조`
        // arm 은 legacy 이름으로 들어오는 경우고, 이 셋은 문서가 `HY…` 이름을 직접
        // 쓰는 경우라 별도 arm 이 필요하다(#6263 신고 7문서 실측).
        //
        // headless Chrome 통제 실측(`'X',serif` 를 없는 글꼴 기준선과 픽셀 차분):
        //   `HY신명조` 0px · `HYSinMyeongJo-Medium` 0px · `HYSinMyeongJo` 3,295px
        //   `HY헤드라인M` 0px · `HYHeadLine-Medium` 0px · `HYHeadLine` 4,785px
        //   `HY그래픽M` 0px · `HYGraphic-Medium` 0px · `HYGraphic` 3,687px
        // 셋 다 한국어 이름과 `-Medium` 원문이 모두 안 잡히고 접미사를 뗀 이름만
        // 잡힌다 — `한양신명조` arm 이 이미 적어 둔 규칙이 그대로 성립한다.
        //
        // name 테이블 실측 — family(ko)/family(en):
        //   H2MJSM.TTF `HY신명조`/`HYSinMyeongJo-Medium`
        //   H2HDRM.TTF `HY헤드라인M`/`HYHeadLine-Medium`
        //   H2GPRM.TTF `HY그래픽M`/`HYGraphic-Medium`
        // 해석되는 이름을 앞에 두고, 원문 en 이름은 다른 매칭 규칙을 쓰는 호스트를
        // 위해 뒤에 남긴다(형제 arm 과 같은 순서 규약).
        "HY신명조" => &[
            "HYSinMyeongJo",
            "HYSinMyeongJo-Medium",
            "HCR Batang",
            "함초롬바탕",
        ],
        "HY헤드라인M" => &[
            "HYHeadLine",
            "HYHeadLine M",
            "HYHeadLine-Medium",
            "HCR Dotum",
            "함초롬돋움",
        ],
        "HY그래픽M" => &["HYGraphic", "HYGraphic-Medium", "HCR Dotum", "함초롬돋움"],
        // [#8575] 설치본 HANYGO250.ttf 의 영문 family. Native 글꼴 목록은 이 이름만
        // 노출해 한국어 이름으로는 같은 face 를 찾지 못하고 대체 글꼴로 그렸다.
        "한컴 윤고딕 250" => &["Haan YGodic 250"],
        // #4739: 구형 정부상징 부처명 face가 없을 때 현재 공식 배포 face를 찾는다.
        // 동일 alias가 아니라 availability 기반 successor이므로 exact legacy 뒤에만 둔다.
        "정부상징 부처명_16040911" | "Government_16040911" => &[
            "ROKG",
            "ROKG R",
            "대한민국정부상징체",
            "대한민국정부상징체 R",
            "ROKGR",
        ],
        _ => &[],
    }
}

/// Native paint와 진단이 같은 요청 사다리를 사용한다.
/// 저장 줄이 없는 HFT 번호는 원 face의 설치 별칭을 함께 찾는다.
pub(crate) fn native_font_family_for_style(style: &TextStyle) -> std::borrow::Cow<'_, str> {
    if !style.fixed_glyph_advances || style.glyph_fallback_advance_explicit {
        return std::borrow::Cow::Borrowed(&style.font_family);
    }
    std::borrow::Cow::Owned(
        style
            .font_family
            .split(',')
            .flat_map(|family| {
                let family = family.trim();
                std::iter::once(family).chain(installed_render_font_aliases(family).iter().copied())
            })
            .collect::<Vec<_>>()
            .join(","),
    )
}

pub(crate) fn internal_font_family_members(font_family: &str) -> Vec<&str> {
    font_family
        .split(',')
        .map(str::trim)
        .filter(|family| !family.is_empty())
        .collect()
}

fn push_unique_family<'a>(
    families: &mut Vec<std::borrow::Cow<'a, str>>,
    family: impl Into<std::borrow::Cow<'a, str>>,
) {
    let family = family.into();
    if !families.iter().any(|existing| existing == &family) {
        families.push(family);
    }
}

/// SVG/CSS `font-family`에서 쓸 단일 인용 family 이름.
///
/// font name 자체에 작은따옴표나 역슬래시가 들어갈 수 있으므로 단순히 `'{}'`로
/// 감싸면 `Tom's Handwriting` 같은 이름이 중간에서 끝나 잘못된 CSS가 된다.
fn css_single_quoted_font_family(font_family: &str) -> String {
    let escaped = font_family.replace('\\', "\\\\").replace('\'', "\\'");
    format!("'{escaped}'")
}

/// Task #1224 ExtraLight family. regular 본문 획 두께용이며 bold 체인에서는 뺀다 (#3772).
pub(crate) const NOTO_SANS_KR_EXTRALIGHT: &str = "Noto Sans KR ExtraLight";

/// 폴백 체인에서 `Noto Sans KR ExtraLight` 항목만 제거한다.
///
/// ExtraLight 는 별도 family 이름이라 `font-weight="bold"` 가 Bold/Regular 로
/// 넘어가지 않는다. svg2pdf 는 faux-bold 를 합성하지 않으므로 bold run 이
/// ExtraLight(200) 에 떨어지면 PDF 굵기가 사라진다 (#3772).
pub(crate) fn drop_noto_sans_kr_extralight(chain: &str) -> String {
    let quoted = [
        format!("'{NOTO_SANS_KR_EXTRALIGHT}',"),
        format!("&apos;{NOTO_SANS_KR_EXTRALIGHT}&apos;,"),
        format!("\"{NOTO_SANS_KR_EXTRALIGHT}\","),
        format!("'{NOTO_SANS_KR_EXTRALIGHT}'"),
        format!("&apos;{NOTO_SANS_KR_EXTRALIGHT}&apos;"),
        format!("\"{NOTO_SANS_KR_EXTRALIGHT}\""),
    ];
    let mut out = chain.to_string();
    for token in &quoted {
        out = out.replace(token, "");
    }
    if out.trim().is_empty() {
        "'Noto Sans KR'".to_string()
    } else {
        out
    }
}

/// 렌더용 폴백 체인 문자열:
/// `요청 face → 설치 successor/alias → base family → 문서 substFont → generic 체인`.
pub fn render_font_family_chain(font_family: &str) -> String {
    render_font_family_chain_for_weight(font_family, false)
}

/// `bold` 이면 ExtraLight 를 빼서 Noto Sans KR Regular/Bold 가 매칭되게 한다 (#3772).
pub fn render_font_family_chain_for_weight(font_family: &str, bold: bool) -> String {
    render_font_family_names_for_weight(font_family, bold)
        .into_iter()
        .map(|family| {
            if family == "serif" || family == "sans-serif" || family == "monospace" {
                family
            } else {
                css_single_quoted_font_family(&family)
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// 호스트의 실제 face 준비 요청도 paint와 같은 별칭·fallback 순서를 소비한다.
/// CSS 인용 전 이름을 공유해 호스트의 실제 family 조회에 인용부호가 섞이지 않게 한다.
pub(crate) fn render_font_family_names_for_weight(font_family: &str, bold: bool) -> Vec<String> {
    let requested = internal_font_family_members(font_family);
    let Some(primary) = requested.first().copied() else {
        return internal_font_family_members(&generic_fallback_for_weight("", bold))
            .into_iter()
            .map(|family| family.trim_matches('\'').to_owned())
            .collect();
    };
    let fb = generic_fallback_for_weight(primary, bold);
    let mut family_names = Vec::new();
    push_unique_family(&mut family_names, primary);
    for alias in installed_render_font_aliases(primary) {
        push_unique_family(&mut family_names, *alias);
    }
    if let Some(base) = base_family_without_weight_suffix(primary) {
        push_unique_family(&mut family_names, base);
    }
    for declared_fallback in requested.into_iter().skip(1) {
        push_unique_family(&mut family_names, declared_fallback);
    }
    let mut families: Vec<String> = family_names
        .iter()
        .map(|family| family.to_string())
        .collect();
    families.extend(
        internal_font_family_members(&fb)
            .into_iter()
            .map(|family| family.trim_matches('\'').to_owned()),
    );
    families
}

/// Canvas 2D 렌더용 인용 font-family 체인.
///
/// [#3314] Canvas API가 요구하는 인용 형식을 유지하면서, 굵기 접미사 face
/// 바로 뒤에 base family를 넣어 generic 폴백보다 먼저 선택되게 한다.
/// 정적 DB 조회의 family key와는 다르다. Canvas 실측은 paint와 이 체인을 공유한다.
pub fn canvas_font_family_chain(font_family: &str) -> String {
    canvas_font_family_chain_for_selection(font_family, false)
}

/// 명시된 글리프 공급자는 주 face 뒤에서 미선택 OS 별칭보다 먼저 소비한다.
/// 일반 설치 글꼴의 별칭 조회 순서는 바꾸지 않는다.
pub(crate) fn canvas_font_family_chain_for_selection(
    font_family: &str,
    explicit_glyph_fallbacks: bool,
) -> String {
    let requested = internal_font_family_members(font_family);
    let Some(primary) = requested.first().copied() else {
        return "sans-serif".to_string();
    };

    let fallback = generic_fallback(primary);
    let mut family_names = Vec::new();
    push_unique_family(&mut family_names, primary);
    if explicit_glyph_fallbacks {
        for declared_fallback in requested.iter().skip(1) {
            push_unique_family(&mut family_names, *declared_fallback);
        }
    }
    for alias in installed_render_font_aliases(primary) {
        push_unique_family(&mut family_names, *alias);
    }
    if let Some(base) = base_family_without_weight_suffix(primary) {
        push_unique_family(&mut family_names, base);
    }
    for declared_fallback in requested.into_iter().skip(1) {
        push_unique_family(&mut family_names, declared_fallback);
    }
    let mut families: Vec<String> = family_names
        .iter()
        .map(|family| format!("\"{}\"", family.replace('"', "\\\"")))
        .collect();
    families.push(fallback.to_string());
    families.join(", ")
}

pub use font_fallback::{generic_fallback, generic_fallback_for_weight};

pub(crate) fn contains_old_hangul_jamo(text: &str) -> bool {
    text.chars().any(|ch| {
        let code = ch as u32;
        matches!(
            code,
            0x1100..=0x11FF | 0xA960..=0xA97F | 0xD7B0..=0xD7FF
        )
    })
}

/// 한컴 Supplementary PUA-A의 사각 안 숫자 값을 반환한다.
///
/// IR은 원문 PUA를 보존하고, 렌더러는 이 값을 사용해 backend/font와 무관한 사각형+숫자를
/// 합성한다.
pub(crate) fn boxed_pua_number(ch: char) -> Option<u32> {
    let code_point = ch as u32;
    // [#6127] U+F02B0 = 네모 안 0 — 한글 2020 실측(2599643 "②⓪⓪" 신청 번호란).
    (0xF02B0..=0xF02C4)
        .contains(&code_point)
        .then(|| code_point - 0xF02B0)
}

/// 렌더러가 테두리와 안쪽 글자로 합성하는 한컴 PUA 기호.
///
/// 평문 흐름에서 1em 전진을 받고, paint는 `enclosed_pua_geometry`의 동봉 em 메트릭으로
/// 테두리와 공급된 일반 글자를 그린다. IR과 표시 문자열은 원 코드포인트를 보존한다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EnclosedPua {
    /// 사각 안 숫자 0~20 (#6127).
    BoxedNumber(u32),
    /// 서명·날인 기호 U+F012B — 타원 안 '인' (#8201).
    CircledSeal,
}

pub(crate) fn enclosed_pua(ch: char) -> Option<EnclosedPua> {
    if ch == '\u{F012B}' {
        return Some(EnclosedPua::CircledSeal);
    }
    boxed_pua_number(ch).map(EnclosedPua::BoxedNumber)
}

impl EnclosedPua {
    /// 테두리 안에 그리는 일반 글자.
    pub(crate) fn inner_text(self) -> String {
        match self {
            EnclosedPua::BoxedNumber(number) => number.to_string(),
            EnclosedPua::CircledSeal => enclosed_pua_geometry::circled_seal_text().to_owned(),
        }
    }

    /// 1em 전진을 정한 근거. 글꼴 결정 진단의 `reason`으로도 노출된다.
    pub(crate) fn width_source(self) -> &'static str {
        match self {
            EnclosedPua::BoxedNumber(_) => "boxedPuaFullwidth",
            EnclosedPua::CircledSeal => "circledSealPuaFullwidth",
        }
    }
}

/// 실제 `CharOverlap`에 저장된 한컴 사각 안 숫자의 렌더 의미를 반환한다 (#4158).
///
/// 이 PUA 범위는 문자 자체가 사각형 의미를 포함하므로 raw `border_type=0`이어도 사각형을
/// 그린다. 작성된 명시적 테두리는 보존한다. 다중 문자 겹침은 별도의 자리별 PUA 디코더가
/// 담당하므로 여기서는 의도적으로 제외한다.
pub(crate) fn boxed_pua_char_overlap_semantics(
    chars: &[char],
    raw_border_type: u8,
) -> Option<(u32, u8)> {
    let [ch] = chars else {
        return None;
    };
    let number = boxed_pua_number(*ch)?;
    let effective_border = if raw_border_type == 0 {
        3
    } else {
        raw_border_type
    };
    Some((number, effective_border))
}

// ============================================================
// 자동 번호 매기기 (AutoNumber)
// ============================================================

use crate::model::control::AutoNumberType;

/// 자동 번호 카운터
///
/// 각 번호 종류별로 카운터를 유지하여 순차적인 번호를 생성한다.
#[derive(Debug, Clone, Default)]
pub struct AutoNumberCounter {
    /// 그림 번호
    pub picture: u16,
    /// 표 번호
    pub table: u16,
    /// 수식 번호
    pub equation: u16,
    /// 각주 번호
    pub footnote: u16,
    /// 미주 번호
    pub endnote: u16,
    /// 쪽 번호
    pub page: u16,
}

impl AutoNumberCounter {
    /// 새 카운터 생성
    pub fn new() -> Self {
        Self::default()
    }

    /// 번호 증가 후 현재 값 반환
    pub fn increment(&mut self, number_type: AutoNumberType) -> u16 {
        match number_type {
            AutoNumberType::Picture => {
                self.picture += 1;
                self.picture
            }
            AutoNumberType::Table => {
                self.table += 1;
                self.table
            }
            AutoNumberType::Equation => {
                self.equation += 1;
                self.equation
            }
            AutoNumberType::Footnote => {
                self.footnote += 1;
                self.footnote
            }
            AutoNumberType::Endnote => {
                self.endnote += 1;
                self.endnote
            }
            AutoNumberType::Page => {
                self.page += 1;
                self.page
            }
            // 총 쪽수는 카운터로 증가시키는 값이 아니라 페이지네이션이 끝난 뒤
            // 알려지는 문서 전체 쪽수를 그대로 표시하는 필드라 여기서 처리하지 않는다.
            AutoNumberType::TotalPage => 0,
        }
    }

    /// 현재 번호 조회 (증가 없이)
    pub fn current(&self, number_type: AutoNumberType) -> u16 {
        match number_type {
            AutoNumberType::Picture => self.picture,
            AutoNumberType::Table => self.table,
            AutoNumberType::Equation => self.equation,
            AutoNumberType::Footnote => self.footnote,
            AutoNumberType::Endnote => self.endnote,
            AutoNumberType::Page => self.page,
            AutoNumberType::TotalPage => 0,
        }
    }

    /// 모든 카운터 초기화
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// 번호 형식. 문단 번호(표 41)와 각주·미주·쪽 번호·자동 번호(표 134)가 같은 0~16 코드를 쓴다.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum NumberFormat {
    /// 아라비아 숫자: 1, 2, 3
    #[default]
    Digit,
    /// 원 문자: ①, ②, ③
    CircledDigit,
    /// 로마 숫자 대문자: I, II, III
    RomanUpper,
    /// 로마 숫자 소문자: i, ii, iii
    RomanLower,
    /// 영문 대문자: A, B, C
    LatinUpper,
    /// 영문 소문자: a, b, c
    LatinLower,
    /// 원 영문 대문자: Ⓐ, Ⓑ, Ⓒ
    CircledLatinUpper,
    /// 원 영문 소문자: ⓐ, ⓑ, ⓒ
    CircledLatinLower,
    /// 한글 가나다: 가, 나, 다
    HangulGaNaDa,
    /// 원 한글 가나다: ㉮, ㉯, ㉰
    CircledHangulGaNaDa,
    /// 한글 자모: ㄱ, ㄴ, ㄷ
    HangulJamo,
    /// 원 한글 자모: ㉠, ㉡, ㉢
    CircledHangulJamo,
    /// 한글 일이삼: 일, 이, 삼
    HangulNumber,
    /// 한자 一二三: 一, 二, 三
    HanjaNumber,
    /// 원 한자: ㊀, ㊁, ㊂
    CircledHanjaNumber,
    /// 천간 한글: 갑, 을, 병
    HangulGapEul,
    /// 천간 한자: 甲, 乙, 丙
    HanjaGapEul,
    /// 4가지 기호(*, †, ‡, §)를 차례로 쓰고, 한 바퀴 돌 때마다 하나씩 더 겹친다.
    FourSymbol,
}

impl NumberFormat {
    /// HWP 번호 모양 코드(표 41·표 134)에서 변환한다. 사용자 문자(0x81)는 그 문자를 아는
    /// 호출하는 쪽이 따로 다루고 여기서는 숫자로 둔다.
    pub fn from_hwp_format(format: u8) -> Self {
        match format {
            1 => NumberFormat::CircledDigit,
            2 => NumberFormat::RomanUpper,
            3 => NumberFormat::RomanLower,
            4 => NumberFormat::LatinUpper,
            5 => NumberFormat::LatinLower,
            6 => NumberFormat::CircledLatinUpper,
            7 => NumberFormat::CircledLatinLower,
            8 => NumberFormat::HangulGaNaDa,
            9 => NumberFormat::CircledHangulGaNaDa,
            10 => NumberFormat::HangulJamo,
            11 => NumberFormat::CircledHangulJamo,
            12 => NumberFormat::HangulNumber,
            13 => NumberFormat::HanjaNumber,
            14 => NumberFormat::CircledHanjaNumber,
            15 => NumberFormat::HangulGapEul,
            16 => NumberFormat::HanjaGapEul,
            0x80 => NumberFormat::FourSymbol,
            _ => NumberFormat::Digit,
        }
    }
}

/// 번호를 문자열로 변환한다. 글자 차례가 있는 모양은 한/글처럼 차례를 넘으면 처음으로
/// 돌아간다(한/글 12.30 Mac: ⑳ 다음 ①, Z 다음 A, ㅎ 다음 ㄱ, 癸 다음 甲).
pub fn format_number(number: u16, format: NumberFormat) -> String {
    match format {
        NumberFormat::Digit => number.to_string(),
        NumberFormat::CircledDigit => format_cycle(number, &CIRCLED_DIGITS),
        NumberFormat::RomanUpper => format_roman(number, true),
        NumberFormat::RomanLower => format_roman(number, false),
        NumberFormat::LatinUpper => format_cycle(number, &LATIN_UPPER),
        NumberFormat::LatinLower => format_cycle(number, &LATIN_LOWER),
        NumberFormat::CircledLatinUpper => format_cycle(number, &CIRCLED_LATIN_UPPER),
        NumberFormat::CircledLatinLower => format_cycle(number, &CIRCLED_LATIN_LOWER),
        NumberFormat::HangulGaNaDa => format_hangul_ganada(number),
        NumberFormat::CircledHangulGaNaDa => format_cycle(number, &CIRCLED_GANADA),
        NumberFormat::HangulJamo => format_cycle(number, &JAMO),
        NumberFormat::CircledHangulJamo => format_cycle(number, &CIRCLED_JAMO),
        NumberFormat::HangulNumber => format_hangul_number(number),
        NumberFormat::HanjaNumber => format_hanja_number(number),
        NumberFormat::CircledHanjaNumber => format_cycle(number, &CIRCLED_HANJA),
        NumberFormat::HangulGapEul => format_cycle(number, &GAPEUL_HANGUL),
        NumberFormat::HanjaGapEul => format_cycle(number, &GAPEUL_HANJA),
        NumberFormat::FourSymbol => match number.checked_sub(1) {
            // 한/글 12.30 Mac: 1 *, 2 †, 3 ‡, 4 §, 5 **, … 18 †††††.
            Some(index) => FOUR_SYMBOLS[usize::from(index % 4)]
                .to_string()
                .repeat(usize::from(index / 4) + 1),
            None => number.to_string(),
        },
    }
}

const CIRCLED_DIGITS: [char; 20] = [
    '①', '②', '③', '④', '⑤', '⑥', '⑦', '⑧', '⑨', '⑩', '⑪', '⑫', '⑬', '⑭', '⑮', '⑯', '⑰', '⑱', '⑲',
    '⑳',
];
const LATIN_UPPER: [char; 26] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S',
    'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
];
const LATIN_LOWER: [char; 26] = [
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's',
    't', 'u', 'v', 'w', 'x', 'y', 'z',
];
const JAMO: [char; 14] = [
    'ㄱ', 'ㄴ', 'ㄷ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅅ', 'ㅇ', 'ㅈ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ',
];
const CIRCLED_JAMO: [char; 14] = [
    '㉠', '㉡', '㉢', '㉣', '㉤', '㉥', '㉦', '㉧', '㉨', '㉩', '㉪', '㉫', '㉬', '㉭',
];
const CIRCLED_GANADA: [char; 14] = [
    '㉮', '㉯', '㉰', '㉱', '㉲', '㉳', '㉴', '㉵', '㉶', '㉷', '㉸', '㉹', '㉺', '㉻',
];
const CIRCLED_HANJA: [char; 10] = ['㊀', '㊁', '㊂', '㊃', '㊄', '㊅', '㊆', '㊇', '㊈', '㊉'];
const GAPEUL_HANGUL: [char; 10] = ['갑', '을', '병', '정', '무', '기', '경', '신', '임', '계'];
const GAPEUL_HANJA: [char; 10] = ['甲', '乙', '丙', '丁', '戊', '己', '庚', '辛', '壬', '癸'];
const CIRCLED_LATIN_UPPER: [char; 26] = [
    'Ⓐ', 'Ⓑ', 'Ⓒ', 'Ⓓ', 'Ⓔ', 'Ⓕ', 'Ⓖ', 'Ⓗ', 'Ⓘ', 'Ⓙ', 'Ⓚ', 'Ⓛ', 'Ⓜ', 'Ⓝ', 'Ⓞ', 'Ⓟ', 'Ⓠ', 'Ⓡ', 'Ⓢ',
    'Ⓣ', 'Ⓤ', 'Ⓥ', 'Ⓦ', 'Ⓧ', 'Ⓨ', 'Ⓩ',
];
const CIRCLED_LATIN_LOWER: [char; 26] = [
    'ⓐ', 'ⓑ', 'ⓒ', 'ⓓ', 'ⓔ', 'ⓕ', 'ⓖ', 'ⓗ', 'ⓘ', 'ⓙ', 'ⓚ', 'ⓛ', 'ⓜ', 'ⓝ', 'ⓞ', 'ⓟ', 'ⓠ', 'ⓡ', 'ⓢ',
    'ⓣ', 'ⓤ', 'ⓥ', 'ⓦ', 'ⓧ', 'ⓨ', 'ⓩ',
];
const FOUR_SYMBOLS: [char; 4] = ['*', '†', '‡', '§'];

/// 글자 차례에서 번호 자리의 글자를 고르고, 차례를 넘으면 처음으로 돌아간다. 0은 숫자로 쓴다.
fn format_cycle(n: u16, table: &[char]) -> String {
    match n.checked_sub(1) {
        Some(index) => table[usize::from(index) % table.len()].to_string(),
        None => n.to_string(),
    }
}

/// 로마 숫자 변환
fn format_roman(n: u16, upper: bool) -> String {
    if n == 0 || n > 3999 {
        return n.to_string();
    }

    let values = [1000, 900, 500, 400, 100, 90, 50, 40, 10, 9, 5, 4, 1];
    let symbols_upper = [
        "M", "CM", "D", "CD", "C", "XC", "L", "XL", "X", "IX", "V", "IV", "I",
    ];
    let symbols_lower = [
        "m", "cm", "d", "cd", "c", "xc", "l", "xl", "x", "ix", "v", "iv", "i",
    ];

    let symbols = if upper {
        &symbols_upper
    } else {
        &symbols_lower
    };
    let mut result = String::new();
    let mut num = n as i32;

    for (i, &val) in values.iter().enumerate() {
        while num >= val {
            result.push_str(symbols[i]);
            num -= val;
        }
    }
    result
}

/// 한글 가나다 변환. 가~하 14자를 ㅏ·ㅓ·ㅗ·ㅜ·ㅡ·ㅣ 차례로 돌린다(한/글 12.30 Mac:
/// 15 거, 29 고, 43 구, 57 그, 71 기, 84 히, 85 가).
fn format_hangul_ganada(n: u16) -> String {
    // 가나다라마바사아자차카타파하의 초성 순번과 ㅏㅓㅗㅜㅡㅣ의 중성 순번
    const CHOSEONG: [u32; 14] = [0, 2, 3, 5, 6, 7, 9, 11, 12, 14, 15, 16, 17, 18];
    const JUNGSEONG: [u32; 6] = [0, 4, 8, 13, 18, 20];
    let Some(index) = n.checked_sub(1).map(usize::from) else {
        return n.to_string();
    };
    let cho = CHOSEONG[index % 14];
    let jung = JUNGSEONG[index / 14 % 6];
    char::from_u32(0xAC00 + (cho * 21 + jung) * 28)
        .map(String::from)
        .unwrap_or_else(|| n.to_string())
}

/// 한글 숫자 변환 (일, 이, 삼, ...)
fn format_hangul_number(n: u16) -> String {
    const HANGUL_DIGITS: [&str; 10] = ["", "일", "이", "삼", "사", "오", "육", "칠", "팔", "구"];
    const HANGUL_UNITS: [&str; 4] = ["", "십", "백", "천"];
    const HANGUL_LARGE: [&str; 4] = ["", "만", "억", "조"];

    if n == 0 {
        return "영".to_string();
    }

    let mut result = String::new();
    let mut num = n as u32;
    let mut large_unit = 0;

    while num > 0 {
        let group = (num % 10000) as usize;
        if group > 0 {
            let mut group_str = String::new();
            let mut g = group;
            let mut unit = 0;

            while g > 0 {
                let digit = g % 10;
                if digit > 0 {
                    let digit_str = if digit == 1 && unit > 0 {
                        ""
                    } else {
                        HANGUL_DIGITS[digit]
                    };
                    group_str.insert_str(0, HANGUL_UNITS[unit]);
                    group_str.insert_str(0, digit_str);
                }
                g /= 10;
                unit += 1;
            }
            group_str.push_str(HANGUL_LARGE[large_unit]);
            result.insert_str(0, &group_str);
        }
        num /= 10000;
        large_unit += 1;
    }
    result
}

/// 한자 숫자 변환 (一, 二, 三, ...)
fn format_hanja_number(n: u16) -> String {
    const HANJA_DIGITS: [&str; 10] = ["", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    const HANJA_UNITS: [&str; 4] = ["", "十", "百", "千"];
    const HANJA_LARGE: [&str; 4] = ["", "萬", "億", "兆"];

    if n == 0 {
        return "零".to_string();
    }

    let mut result = String::new();
    let mut num = n as u32;
    let mut large_unit = 0;

    while num > 0 {
        let group = (num % 10000) as usize;
        if group > 0 {
            let mut group_str = String::new();
            let mut g = group;
            let mut unit = 0;

            while g > 0 {
                let digit = g % 10;
                if digit > 0 {
                    let digit_str = if digit == 1 && unit > 0 {
                        ""
                    } else {
                        HANJA_DIGITS[digit]
                    };
                    group_str.insert_str(0, HANJA_UNITS[unit]);
                    group_str.insert_str(0, digit_str);
                }
                g /= 10;
                unit += 1;
            }
            group_str.push_str(HANJA_LARGE[large_unit]);
            result.insert_str(0, &group_str);
        }
        num /= 10000;
        large_unit += 1;
    }
    result
}

/// [#7470] 빈 host 줄이 문단 기준 자리차지 개체의 **띠 안에 흡수**되는가.
///
/// 한/글은 비TAC · `vert=Para` · TopAndBottom 개체에 줄 폭 전체가 막힌 host 줄을
/// `segment_width = 0` 으로 저장하고, 그 줄의 높이·줄간격을 개체 띠와 별도로 전진하지 않는다
/// (다음 문단 저장 vpos − 현 vpos = 개체 높이). `sw > 0`(개체 옆에 줄 폭이 남음)인 빈 host 는
/// 종전처럼 개체 뒤에 host 한 줄을 더 전진한다(pr-149, Task #683).
///
/// ```text
///   156636617 pi74  그림 h=20409  host lh=1100 ls=772 sw=0      다음 vpos − 현 vpos = 20409
///   memo_field pi331 그림 h=20218 host lh=1200 ls=480 sw=0      다음 vpos − 현 vpos = 20218
///   pr-149          그림 h=15696  host lh=1000 ls=600 sw=42520  host 한 줄 추가 전진
/// ```
///
/// 조판과 배치가 같은 판별을 쓰도록 한 곳에 둔다. 미주 흐름은 별도 조판 경로라 배치도 본문 단에서만
/// 이 판별을 쓴다.
pub(crate) fn empty_host_line_absorbed_by_topbottom_float(
    para: &crate::model::paragraph::Paragraph,
    common: &crate::model::shape::CommonObjAttr,
) -> bool {
    use crate::model::shape::{TextWrap, VertRelTo};

    // 띠가 host 줄 상자 안에서 시작하면 host 줄은 띠 안에 든다. 다음 문단의 저장 vpos 는
    // 문단 시작 + max(위 간격, 세로 오프셋) + 개체 높이다(hwpspec 구역 3 첫 쪽: 오프셋 115HU,
    // 0 + 115 + 4428 = 4543 · PrEP 3.214: 위 간격 500·오프셋 504HU, 45884 + 504 + 20145 =
    // 66533). 오프셋이 줄 상자 아래면 host 줄은 개체 위에 따로 놓인다(#6888).
    if common.treat_as_char
        || !matches!(common.text_wrap, TextWrap::TopAndBottom)
        || !matches!(common.vert_rel_to, VertRelTo::Para)
    {
        return false;
    }
    let has_visible_text = para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}');
    if has_visible_text || para.line_segs.len() != 1 {
        return false;
    }
    let seg = &para.line_segs[0];
    let offset = crate::renderer::float_placement::signed_hwpunit(common.vertical_offset);
    let stored_absorbed = seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
        == 0
        && seg.segment_width == 0;
    // No-LINE_SEG HWPX reflow creates a nominal blank line even for a
    // full-column, zero-offset picture that owns the complete line band.
    // The blank cannot coexist with that picture in the same vertical slot.
    let computed_absorbed = seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
        != 0
        && offset == 0
        && common.flow_with_text
        && seg.segment_width > 0
        && common.width >= seg.segment_width as u32
        && common.height >= seg.line_height.max(1) as u32
        && matches!(para.controls.as_slice(), [crate::model::control::Control::Picture(pic)]
                if pic.caption.is_none());
    (stored_absorbed || computed_absorbed) && (0..seg.line_height.max(1)).contains(&offset)
}

/// 글 없는 host 의 줄 상자가 자기 문단 기준 위아래 개체의 띠 **위에** 따로 놓이는가 — 세로
/// 오프셋이 저장 줄 높이 이상이라 띠가 줄 상자 아래에서 시작한다(#6133 의 표 판정과 같은 경계).
/// 그때 다음 문단은 `max(host 줄 끝, 띠 아래끝)` 에서 시작한다: 1351000-201500141 pi613 줄
/// 23224·lh 1000·오프셋 1105 → 다음 저장 vpos 42040 = 23224 + 1105 + 17711(그림 띠 끝). 줄이
/// 띠 안에서 시작하면(오프셋 < 줄 높이) 종전대로 줄은 띠 아래로 밀리거나(#409) 띠에
/// 흡수된다([`empty_host_line_absorbed_by_topbottom_float`]).
/// 저장 줄이 띠 아래끝에 놓였으면(3780000-202000005 pi1042: 앞 줄 끝 2900 근처 + 오프셋 3409
/// + 그림 23700 → 줄 vpos 30849) 줄은 띠 아래에 있으므로 이 판정에서 뺀다.
pub(crate) fn textless_host_line_above_topbottom_float(
    paragraphs: &[crate::model::paragraph::Paragraph],
    para_index: usize,
    common: &crate::model::shape::CommonObjAttr,
) -> bool {
    use crate::model::shape::{TextWrap, VertRelTo};

    let Some(para) = paragraphs.get(para_index) else {
        return false;
    };
    if common.treat_as_char
        || !matches!(common.text_wrap, TextWrap::TopAndBottom)
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
    {
        return false;
    }
    let [seg] = para.line_segs.as_slice() else {
        return false;
    };
    let offset = crate::renderer::float_placement::signed_hwpunit(common.vertical_offset);
    // 저장 줄이 띠보다 앞(문단 시작)에 있을 때만 줄이 띠 위에 따로 있다. 한/글이 줄을
    // 띠 아래로 내려 저장했으면(앞 흐름 끝 + 오프셋 + 띠 = 줄 vpos) 종전 경로가 맞다.
    // 앞 문단보다 위에 저장된 줄은 새 쪽을 연 줄이라 띠가 쪽 맨 위에서 시작한다.
    let opens_page = para_index
        .checked_sub(1)
        .and_then(|previous| paragraphs.get(previous)?.line_segs.last())
        .is_some_and(|previous| seg.vertical_pos < previous.vertical_pos);
    let line_before_band = if opens_page {
        seg.vertical_pos < offset.saturating_add(common.height as i32)
    } else {
        stored_previous_flow_end_hu(paragraphs, para_index)
            .is_none_or(|prev_end| seg.vertical_pos < prev_end.saturating_add(offset))
    };
    seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && seg.line_height > 0
        && offset >= seg.line_height
        && line_before_band
}

/// 띠에 흡수된 빈 host 줄([`empty_host_line_absorbed_by_topbottom_float`])이 흐름에서 돌려받는
/// 높이(px). 문단 측정은 `위 간격 + 줄 높이 + 줄간격 + 아래 간격` 을 이미 더했고, 띠(바깥 여백을
/// 포함한 개체 상자)는 배치 `layout_body_picture` 와 같이 문단 시작 + 세로 오프셋에서 시작해
/// 위 여백 뒤에 개체를 둔다. 그래서 측정이 더한 높이 가운데 `세로 오프셋 + 위 여백` 을 넘는
/// 부분을 돌려준다. 다음 문단은 띠 아래끝에서 시작하므로 host 의 아래 간격도 띠 안에 든다([#8795]
/// 1351000-201500141 pi975: 아래 간격 1000HU, 다음 저장 vpos 32185 = 오프셋 307 + 그림 31878.
/// 배치 `layout_shape_item` 도 그림 아래끝에서 다음 문단을 잇는다).
///
/// 위 간격은 띠 시작을 미루지 않는다([#8997] 1543000-202100035 s2 pi952: 위 간격 500·오프셋 0·
/// 위아래 여백 283HU 의 캡션 그림, 다음 문단 저장 vpos 20984 = 500 + 283 + 19918 + 283 —
/// 문단 시작은 저장 줄 vpos 500 에서 위 간격을 뺀 0 이고, 한컴 Print 의 캡션 위끝도 본문 위끝 +
/// 위 여백이다).
pub(crate) fn absorbed_host_line_return_px(
    para: &crate::model::paragraph::Paragraph,
    common: &crate::model::shape::CommonObjAttr,
    spacing_before_px: f64,
    spacing_after_px: f64,
    dpi: f64,
) -> f64 {
    if !empty_host_line_absorbed_by_topbottom_float(para, common) {
        return 0.0;
    }
    let Some(seg) = para.line_segs.first() else {
        return 0.0;
    };
    let offset = hwpunit_to_px(
        crate::renderer::float_placement::signed_hwpunit(common.vertical_offset),
        dpi,
    );
    let margin_top = hwpunit_to_px(common.margin.top as i32, dpi);
    spacing_before_px.max(0.0)
        + hwpunit_to_px(seg.line_height + seg.line_spacing, dpi)
        + spacing_after_px.max(0.0)
        - offset
        - margin_top
}

/// 앞 문단의 위아래 그림 띠가 이 문단의 앞 간격을 삼킨 높이(px).
///
/// 문단 위끝은 앞 host 줄 뒤에 있고, 띠가 첫 줄만 띠 아래끝으로 밀어낸다. 그래서 저장 줄이 띠
/// 아래끝에 앞 간격 없이 붙어 있으면 문단 위끝은 띠 아래끝보다 앞 간격만큼 위다. 문단 기준
/// 개체는 그 위끝에서 잰다(문서 이슈 #831 87쪽 문단 626: 그림 띠 끝 23962 = 줄 23962, 앞 간격
/// 200·표 오프셋 834·높이 6600 → 다음 줄 31196, 한/글 2020 Print 표 위끝 = 23762 + 834).
pub(crate) fn spacing_before_absorbed_by_previous_band_px(
    prev: Option<&crate::model::paragraph::Paragraph>,
    para: &crate::model::paragraph::Paragraph,
    spacing_before_px: f64,
) -> f64 {
    use crate::model::control::Control;
    use crate::model::paragraph::LineSeg;

    let (Some(prev), Some(line)) = (prev, para.line_segs.first()) else {
        return 0.0;
    };
    let ([Control::Picture(_)], [host]) = (prev.controls.as_slice(), prev.line_segs.as_slice())
    else {
        return 0.0;
    };
    let synthetic = |seg: &LineSeg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0;
    if spacing_before_px <= 0.0
        || synthetic(line)
        || synthetic(host)
        || prev.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
        || stored_flow_end_hu(prev) != Some(line.vertical_pos)
        || host
            .vertical_pos
            .saturating_add(host.line_height)
            .saturating_add(host.line_spacing)
            >= line.vertical_pos
    {
        return 0.0;
    }
    spacing_before_px
}

/// 글이 있는 host 의 줄이 모두 자기 위아래 그림 띠 위에 있고, 다음 저장 줄이 띠 아래끝에서
/// 시작한다고 저장 사다리가 증언하는가. 그때 다음 문단은 `문단 위끝 + 오프셋 + 띠` 에서 시작하고
/// 줄 끝과 띠 사이의 빈자리도 흐름이 소비한다(문서 이슈 #831 116쪽 문단 906: 줄 25279, 앞 간격
/// 200, 오프셋 1846, 그림 12835 → 다음 줄 39760 = 25079 + 1846 + 12835).
pub(crate) fn stored_text_host_line_above_topbottom_float(
    para: &crate::model::paragraph::Paragraph,
    next: Option<&crate::model::paragraph::Paragraph>,
    common: &crate::model::shape::CommonObjAttr,
    spacing_before_px: f64,
    next_spacing_before_px: f64,
    dpi: f64,
) -> bool {
    use crate::model::paragraph::LineSeg;
    use crate::model::shape::{TextWrap, VertRelTo};

    let (Some(first), Some(last)) = (para.line_segs.first(), para.line_segs.last()) else {
        return false;
    };
    let Some(next_line) = next.and_then(|next| next.line_segs.first()) else {
        return false;
    };
    if common.treat_as_char
        || para.controls.len() != 1
        || !matches!(common.text_wrap, TextWrap::TopAndBottom)
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || !para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
        || para
            .line_segs
            .iter()
            .chain([next_line])
            .any(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return false;
    }
    let top = first
        .vertical_pos
        .saturating_sub(px_to_hwpunit(spacing_before_px, dpi));
    let band_top = top.saturating_add(crate::renderer::float_placement::signed_hwpunit(
        common.vertical_offset,
    ));
    let band_bottom = band_top
        .saturating_add(common.height as i32)
        .saturating_add(i32::from(common.margin.bottom));
    last.vertical_pos.saturating_add(last.line_height) <= band_top
        && (next_line.vertical_pos
            - band_bottom
            - px_to_hwpunit(next_spacing_before_px.max(0.0), dpi))
        .abs()
            <= 2
}

/// 글줄 아래에 놓인 자리차지 그림 띠가 다음 문단의 앞 간격을 흡수했다고 저장 사다리가 증언할 때의 자리.
///
/// 띠는 다음 문단의 첫 줄만 띠 아래끝으로 민다. 다음 문단의 앞 간격은 띠 안에 들어가므로 그 줄은
/// 앞 간격 없이 띠 아래끝에 붙는다(식중독 안전관리 보고서 250쪽 문단 175: 문단 위끝 18883 + 오프셋
/// 6118 + 그림 25941 = 다음 줄 50942, 다음 문단 앞 간격 500). 그림이 마지막 줄에 달렸으면 오프셋은
/// 그 줄에서 잰다(같은 문서 277쪽 문단 133: 3200 + 2915 + 26172 = 32287).
/// 등식이 정확히 맞을 때만 (문단 위끝에서 오프셋 기준까지의 거리, 흡수된 앞 간격)을 px로 돌려준다.
pub(crate) fn text_host_band_absorbing_next_spacing_px(
    para: &crate::model::paragraph::Paragraph,
    next: Option<&crate::model::paragraph::Paragraph>,
    control_index: usize,
    common: &crate::model::shape::CommonObjAttr,
    spacing_before_px: f64,
    next_spacing_before_px: f64,
    dpi: f64,
) -> Option<(f64, f64)> {
    use crate::model::paragraph::{LineSeg, Paragraph};
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};

    let stored = |p: &Paragraph| {
        !p.stored_text_partition_is_dirty()
            && !p.cell_format_vpos_dirty
            && !p.stored_flow_shifted
            && p.line_segs
                .iter()
                .all(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
    };
    let next = next?;
    let (first, last) = (para.line_segs.first()?, para.line_segs.last()?);
    let next_line = next.line_segs.first()?;
    let offset = crate::renderer::float_placement::signed_hwpunit(common.vertical_offset);
    if next_spacing_before_px <= 0.0
        || offset < 0
        || common.treat_as_char
        || para.controls.len() != 1
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || !para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
        || !stored(para)
        || !stored(next)
    {
        return None;
    }
    let top = first.vertical_pos - px_to_hwpunit(spacing_before_px, dpi);
    let line = crate::renderer::layout::control_line_seg_index(para, control_index)?;
    let anchor = match line {
        0 => top,
        line if line + 1 == para.line_segs.len() => last.vertical_pos,
        _ => return None,
    };
    let band_top = anchor.checked_add(offset)?;
    let band_end = band_top
        .checked_add(i32::from(common.margin.top))?
        .checked_add(i32::try_from(common.height).ok()?)?
        .checked_add(i32::from(common.margin.bottom))?;
    (last.vertical_pos.checked_add(last.line_height)? <= band_top
        && next_line.vertical_pos == band_end)
        .then(|| (hwpunit_to_px(anchor - top, dpi), next_spacing_before_px))
}

/// 앞 문단이 저장 사다리에서 차지한 끝 — 마지막 줄 아래끝과, 앞 문단 자신의 문단 기준
/// 위아래(TopAndBottom) 개체가 저장 좌표에서 차지한 띠 아래끝 중 큰 값.
///
/// [#1079] 의 «그림 para 줄 앞 gap ≥ 그림 높이 → 파일 vpos 가 이 문단의 그림 공간을 이미
/// 반영» 판정은 그 gap 이 **이 문단의** 개체 자리일 때만 맞다. 앞 문단의 자리차지 그림이
/// 줄 아래로 내려와 만든 gap 을 이 문단 그림의 자리로 읽으면, 조판은 이 그림 높이를 더하지
/// 않고 배치는 그림을 줄 위 gap 안에 그려 앞 그림과 겹친다(1351000-201500141 pi613 그림
/// 띠 23224 + 1105 + 17711 = 42040 = pi614 줄). 조판(`typeset`)과 배치(`layout`)가 같은 끝을
/// 쓰도록 한 곳에 둔다.
pub(crate) fn stored_previous_flow_end_hu(
    paragraphs: &[crate::model::paragraph::Paragraph],
    para_index: usize,
) -> Option<i32> {
    stored_flow_end_hu(paragraphs.get(para_index.checked_sub(1)?)?)
}

fn stored_flow_end_hu(prev: &crate::model::paragraph::Paragraph) -> Option<i32> {
    use crate::model::control::Control;
    use crate::model::shape::{TextWrap, VertRelTo};

    let line_end = prev
        .line_segs
        .last()
        .map(|seg| seg.vertical_pos.saturating_add(seg.line_height))?;
    let anchor = prev.line_segs.first()?.vertical_pos;
    let band_end = prev
        .controls
        .iter()
        .filter_map(|control| match control {
            Control::Picture(pic) => Some((&pic.common, i32::from(pic.common.margin.bottom))),
            Control::Shape(shape) => {
                Some((shape.common(), i32::from(shape.common().margin.bottom)))
            }
            // 표의 띠는 위·아래 바깥 여백을 포함한다(1490000-200800034 구역 1 문단 984: 줄
            // 8400 + 141 + 표 28400 + 141 = 문단 985 줄 37082).
            Control::Table(table) => Some((
                &table.common,
                i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom),
            )),
            _ => None,
        })
        .filter(|(common, _)| {
            !common.treat_as_char
                && matches!(common.text_wrap, TextWrap::TopAndBottom)
                && matches!(common.vert_rel_to, VertRelTo::Para)
        })
        .map(|(common, margin)| {
            anchor
                .saturating_add(crate::renderer::float_placement::signed_hwpunit(
                    common.vertical_offset,
                ))
                .saturating_add(common.height as i32)
                .saturating_add(margin)
        })
        .max();
    Some(band_end.map_or(line_end, |end| end.max(line_end)))
}

/// [#1079] 이 문단 첫 저장 줄 앞 gap 이 이 문단의 문단 기준 자리차지 개체 상자를 이미
/// 담고 있는가 — 조판(가산 생략)과 배치(상자를 gap 안에 그림)가 같은 답을 쓴다.
///
/// gap 이 개체 높이 이상이라는 것만으로는 부족하다. 개체 상자는 문단 원점에서 세로
/// 오프셋만큼 내려간 자리에서 시작하므로(HWP 5.0 표 69 개체 공통 속성의 세로 오프셋),
/// gap 이 그 상자를 담으려면 **오프셋 + 높이** 가 gap 안에 들어가야 한다. 오프셋이 gap 보다
/// 큰 개체는 줄 아래에 놓이며, 그 gap 은 앞 문단의 개체·간격이 만든 것이다
/// (성북구 자원순환집행계획 2쪽 pi22: gap 11677HU, 그림 오프셋 48829 + 높이 3008 — 한/글
/// 2020 Print 는 그림을 쪽 아래쪽에 그린다).
pub(crate) fn stored_gap_holds_own_topbottom_object(
    paragraphs: &[crate::model::paragraph::Paragraph],
    para_index: usize,
    common: &crate::model::shape::CommonObjAttr,
    object_height_px: f64,
    dpi: f64,
) -> bool {
    const PUSHDOWN_GAP_TOL_PX: f64 = 8.0;
    if para_index == 0 {
        return false;
    }
    let Some(line) = paragraphs
        .get(para_index)
        .and_then(|para| para.line_segs.first())
        .map(|seg| seg.vertical_pos)
    else {
        return false;
    };
    let Some(prev_end) = stored_previous_flow_end_hu(paragraphs, para_index) else {
        return false;
    };
    if line <= prev_end {
        return false;
    }
    let gap = hwpunit_to_px(line - prev_end, dpi);
    let band = hwpunit_to_px(
        crate::renderer::float_placement::signed_hwpunit(common.vertical_offset)
            .max(0)
            .saturating_add(common.height as i32),
        dpi,
    );
    gap >= object_height_px - PUSHDOWN_GAP_TOL_PX && band <= gap + PUSHDOWN_GAP_TOL_PX
}

/// 같은 문단에 함께 앵커된 문단 기준 자리차지 그림·도형이 저장 gap 을 함께 연다.
/// 저장 줄은 `문단 원점 + 가장 큰 띠` 이므로 각 개체의 위끝은 문단 원점 + 자기 오프셋이다.
/// 자기 띠가 가장 큰 띠보다 짧은 개체를 저장 줄 윗변에 바닥 맞추면 그 차이만큼 내려간다.
/// 돌려주는 값은 저장 줄 윗변에서 문단 원점까지 더 올라가야 할 HU 이며, 앞 흐름 끝을
/// 넘지 않는다(gap 이 담지 못한 형제 띠로 원점을 추정하지 않는다).
pub(crate) fn coanchored_topbottom_band_excess_hu(
    paragraphs: &[crate::model::paragraph::Paragraph],
    para_index: usize,
    control_index: usize,
    dpi: f64,
) -> i32 {
    use crate::model::control::Control;
    use crate::model::shape::{CommonObjAttr, TextWrap, VertRelTo};
    let Some(para) = paragraphs.get(para_index) else {
        return 0;
    };
    let band = |control: &Control| -> Option<i64> {
        let (common, caption): (&CommonObjAttr, i64) = match control {
            Control::Picture(picture) => (
                &picture.common,
                crate::renderer::layout::picture_vertical_caption_hu(picture, dpi),
            ),
            Control::Shape(shape) => (shape.common(), 0),
            _ => return None,
        };
        (!common.treat_as_char
            && common.vert_rel_to == VertRelTo::Para
            && common.text_wrap == TextWrap::TopAndBottom)
            .then(|| {
                i64::from(
                    crate::renderer::float_placement::signed_hwpunit(common.vertical_offset).max(0),
                ) + i64::from(common.height)
                    + i64::from(common.margin.top)
                    + i64::from(common.margin.bottom)
                    + caption
            })
    };
    let Some(own) = para.controls.get(control_index).and_then(band) else {
        return 0;
    };
    let widest = para
        .controls
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != control_index)
        .filter_map(|(_, control)| band(control))
        .max()
        .unwrap_or(own);
    let (Some(line), Some(prev_end)) = (
        para.line_segs
            .first()
            .map(|seg| i64::from(seg.vertical_pos)),
        stored_previous_flow_end_hu(paragraphs, para_index).map(i64::from),
    ) else {
        return 0;
    };
    let room = line - prev_end - own;
    i32::try_from((widest - own).clamp(0, room.max(0))).unwrap_or(0)
}

/// [#6888] **자기 앵커보다 아래로 떨어진 자리차지(TopAndBottom) 개체**인가.
///
/// `#409` 는 비-TAC · `vert=Para` · TopAndBottom 개체가 뒤따르는 콘텐츠를 개체 높이만큼
/// 밀어낸다고 보고 조판·배치 양쪽에서 그 높이를 흐름에 계상한다. 그 전제는 밴드가
/// **앵커에서 시작할 때**(`vertOffset == 0`) 참이다. 양수 오프셋이 밴드를 아래로 내려
/// 놓으면 그 사이에 들어갈 콘텐츠는 밀릴 이유가 없다.
///
/// 판별은 문서가 준다 — **다음 문단의 저장 `vpos` 가 이 문단 마지막 줄 바로 뒤**면
/// 한글이 개체 자리를 만들어 주지 않았다는 증언이다.
///
/// ```text
///   156730935 1쪽  도형 h=62.7px  vOff=150.3px (TopAndBottom, vert=Para)
///   p17 마지막 vpos 61789 + lh 1400 + ls 420 = 63609
///   p18 저장 vpos                            63609      ← 틈 0
///   종전: 흐름·배치가 각각 +62.7px  → 담당자 표가 본문을 49.3px 넘어 사라진다
///   정본: 표 945.2..1013.6(본문 안) · 도형 1018.7(표 아래)
/// ```
///
/// 조판(`typeset`)과 배치(`layout`)가 **같은 답**을 써야 `#409` 가 막으려던 desync 가
/// 생기지 않으므로 한 곳에 둔다.
pub(crate) fn topbottom_float_displaced_below_following_flow(
    para: &crate::model::paragraph::Paragraph,
    next_para: Option<&crate::model::paragraph::Paragraph>,
    common: &crate::model::shape::CommonObjAttr,
    dpi: f64,
) -> bool {
    use crate::model::shape::{TextWrap, VertRelTo};

    if common.treat_as_char
        || !matches!(common.text_wrap, TextWrap::TopAndBottom)
        || !matches!(common.vert_rel_to, VertRelTo::Para)
    {
        return false;
    }
    let v_off = hwpunit_to_px(
        crate::renderer::float_placement::signed_hwpunit(common.vertical_offset),
        dpi,
    );
    if v_off <= 0.5 {
        return false;
    }
    // 밴드 상단 = 앵커 문단의 첫 줄 + 세로 오프셋. 저장 사다리와 같은 좌표계다.
    let Some(anchor_vpos) = para
        .line_segs
        .first()
        .filter(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
        .map(|seg| seg.vertical_pos)
    else {
        return false;
    };
    let band_top = anchor_vpos.saturating_add(crate::renderer::float_placement::signed_hwpunit(
        common.vertical_offset,
    ));

    next_para
        .and_then(|next| next.line_segs.last())
        .filter(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
        .is_some_and(|next_last| {
            // 다음 문단이 사다리에서 차지하는 바닥. 밴드가 **그 아래에서** 시작하면
            // 사이에 들어갈 콘텐츠가 밀릴 이유가 없다. "틈이 없다"보다 강한 조건이다 —
            // 오프셋이 작아 밴드가 다음 콘텐츠와 겹치면 종전대로 밀어낸다.
            let next_bottom = next_last
                .vertical_pos
                .saturating_add(next_last.line_height.max(0));
            next_last.vertical_pos > anchor_vpos && band_top >= next_bottom
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::ResolvedImageKind;
    use crate::renderer::image_resolver::{
        bmp_bytes_to_png_bytes, grayscale_jpeg_bytes_to_png_bytes, resolve_image_payload,
    };
    use crate::renderer::render_tree::ImageNode;
    use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
    use std::io::Cursor;

    #[test]
    fn positive_distribution_spacing_is_not_part_of_glyph_fit_advance() {
        let positive = TextStyle {
            extra_char_spacing: 12.0,
            ..Default::default()
        };
        assert_eq!(positive.glyph_fit_advance(20.0), Some(8.0));

        let zero = TextStyle::default();
        assert_eq!(zero.glyph_fit_advance(8.0), Some(8.0));

        let negative = TextStyle {
            extra_char_spacing: -3.0,
            ..Default::default()
        };
        assert_eq!(negative.glyph_fit_advance(5.0), Some(5.0));
    }

    #[test]
    fn issue_2809_negative_letter_spacing_does_not_compress_canvas_glyph() {
        let style = TextStyle {
            fixed_glyph_advances: true,
            letter_spacing: -7.5,
            ..Default::default()
        };
        assert_eq!(
            canvas_cluster_fit(&style, "a", 7.5, 15.0, None, false),
            None
        );
        assert_eq!(canvas_cluster_fit(&style, "a", 7.5, 15.0, None, true), None);

        let mut fonts = native_pua_fonts::NativePuaFonts::default();
        fonts
            .register_otf_for_source(
                "source",
                false,
                false,
                true,
                include_bytes!("../../tests/fixtures/fonts/RHWPEquationLatinOnly.ttf"),
                0,
            )
            .unwrap();
        let style = TextStyle {
            source_font_is_ttf: true,
            letter_spacing: -0.4,
            native_otf_metrics: fonts.get_otf_for_source("source", false, false, true),
            ..Default::default()
        };
        assert_eq!(
            canvas_cluster_fit(&style, "∙", 6.0, 12.0, Some((0.0, 3.0)), false),
            Some((1.0, -3.0))
        );
        assert_eq!(
            canvas_cluster_fit(&style, "∘", 6.0, 12.0, Some((0.0, 3.0)), false),
            Some((1.0, -3.0))
        );
        assert_eq!(
            canvas_cluster_fit(&style, "∙", 6.0, 12.0, Some((0.0, 6.4)), false),
            Some((1.0, -3.0))
        );
        assert_eq!(
            canvas_cluster_fit(&style, "∙", 6.0, 12.0, Some((0.0, 6.8)), false),
            Some((1.0, -3.0))
        );
        assert_eq!(
            canvas_cluster_fit(&style, "A", 6.0, 12.0, Some((0.0, 3.0)), false),
            None
        );
        assert_eq!(
            canvas_cluster_fit(&style, "∙", 6.0, 12.0, Some((0.0, 9.0)), false),
            None
        );

        let declared = TextStyle {
            font_family: "휴먼명조,Haansoft Batang".into(),
            glyph_fallback_advance_explicit: true,
            source_font_is_ttf: true,
            ..Default::default()
        };
        assert_eq!(
            measured_glyph_supplier::family(&declared, "․"),
            Some("Haansoft Batang")
        );
        let other = TextStyle {
            font_family: "휴먼명조,Noto Serif".into(),
            ..declared
        };
        assert_eq!(measured_glyph_supplier::family(&other, "․"), None);

        let mut hancom = TextStyle {
            font_family: "한컴바탕,Haansoft Batang".into(),
            source_font_is_ttf: true,
            hangul2024_layout: true,
            ..Default::default()
        };
        for bold in [false, true] {
            hancom.bold = bold;
            for glyph in ["「", "」", "【", "】", "․"] {
                assert_eq!(
                    measured_glyph_supplier::family(&hancom, glyph),
                    Some("HCR Batang"),
                    "{glyph} bold={bold}"
                );
                let (paint, css) = measured_glyph_supplier::canvas_paint(&hancom, glyph).unwrap();
                assert_eq!(paint.font_family, "HCR Batang");
                assert!(css.contains("HCR Batang"));
                assert_eq!(paint.bold, bold);
                assert_eq!(faux_bold_stroke_width(&paint, 12.0), None);
                assert_eq!(hancom.font_family, "한컴바탕,Haansoft Batang");
            }
        }
        assert_eq!(measured_glyph_supplier::family(&hancom, "【별"), None);
        hancom.italic = true;
        assert_eq!(measured_glyph_supplier::family(&hancom, "【"), None);
        hancom.italic = false;
        hancom.hangul2024_layout = false;
        assert_eq!(measured_glyph_supplier::family(&hancom, "【"), None);
    }

    #[test]
    fn canvas_glyph_fit_never_stretches_and_keeps_symbol_ink() {
        let style = TextStyle::default();
        assert_eq!(
            canvas_cluster_fit(&style, "가", 7.5, 15.0, None, false),
            Some((0.5, 0.0))
        );
        assert_eq!(
            canvas_cluster_fit(&style, "a", 7.5, 15.0, None, true),
            Some((0.5, 0.0))
        );
        assert_eq!(
            canvas_cluster_fit(&style, "가", 15.0, 14.9, None, false),
            None
        );
        // 고정폭 원 글꼴의 `1` 칸(0.5em)에 대체 글꼴의 좁은 `1`(0.25em).
        // 종전에는 2배로 늘려 굵은 글자처럼 보였다.
        assert_eq!(
            canvas_cluster_fit(&style, "1", 8.0, 4.0, Some((0.0, 2.0)), true),
            Some((1.0, 2.0))
        );
        // HFT 자동 쪽번호(`fixed_glyph_advances`)는 원본 폭 점유 계약을 유지한다.
        let fixed = TextStyle {
            fixed_glyph_advances: true,
            ..Default::default()
        };
        assert_eq!(
            canvas_cluster_fit(&fixed, "1", 8.0, 4.0, Some((0.0, 2.0)), true),
            Some((2.0, 0.0))
        );
        // 전각 대체 글꼴의 `•`: 상자 16px, 잉크 4px, 칸 6px.
        // 종전에는 상자를 칸에 맞춰 0.375배로 눌렀다. 잉크가 칸에 들어가므로
        // 누르지 않고 상자를 칸 가운데에 둔다.
        assert_eq!(
            canvas_cluster_fit(&style, "•", 6.0, 16.0, Some((0.0, 4.0)), false),
            Some((1.0, -5.0))
        );
        // 잉크가 칸보다 넓으면 잉크만 칸 폭에 맞춘다 (상자 폭 배율보다 덜 누른다).
        assert_eq!(
            canvas_cluster_fit(&style, "μ", 6.0, 16.0, Some((0.0, 8.0)), false),
            Some((0.75, -3.0))
        );
        // 한글 음절은 상자를 채우는 glyph라 종전대로 상자 폭을 맞춘다.
        assert_eq!(
            canvas_cluster_fit(&style, "가", 6.0, 16.0, Some((0.0, 4.0)), false),
            Some((0.375, 0.0))
        );
        // #8697 독립 Print의 한양중고딕(HFT) 따옴표는 원래 칸의 왼쪽 잉크 위치를
        // 유지한다. 네 글자의 전진과 베어링은 한컴 2020 문자표에서 측정했다.
        let hft = TextStyle {
            source_font_is_hft: true,
            metric_font_family: Some("한양중고딕 (HFT)".into()),
            ..Default::default()
        };
        let em = hft.effective_font_size();
        for (quote, advance, source_left, substitute_left) in [
            ("‘", 225.0, 71.0, 829.0),
            ("’", 225.0, 60.0, 103.0),
            ("“", 375.0, 71.0, 651.0),
            ("”", 375.0, 60.0, 100.0),
        ] {
            let cell = em * advance / 1000.0;
            let original_left = em * source_left / 1000.0;
            let wide_left = em * substitute_left / 1024.0;
            let (scale, shift) =
                canvas_cluster_fit(&hft, quote, cell, em, Some((wide_left, 1.0)), false)
                    .expect("원 칸보다 넓은 대체 글리프의 잉크 정렬");
            assert_eq!(scale, 1.0);
            assert!((wide_left + shift - original_left).abs() < 1e-9);
            assert_eq!(
                canvas_cluster_fit(&hft, quote, cell, cell, Some((original_left, 1.0)), false),
                None,
            );
        }
        // #10081 한양신명조(HFT) 작은따옴표는 한컴 2024 Print 가 그린 프로그램의
        // 1,024단위 왼쪽 베어링(여는 108, 닫는 97)을 원본 칸에서 유지한다.
        // 큰따옴표·TTF 선언은 독립 기준이 없어 이 맞춤의 대상이 아니다. 굵게는 측정이
        // 보통 굵기의 원본 칸을 주는 한컴 2020 HWPX 인쇄만 같은 잉크 위치를 쓴다.
        let sinmyeong = TextStyle {
            source_font_is_hft: true,
            metric_font_family: Some("한양신명조 (HFT)".into()),
            ..Default::default()
        };
        let bold_fallback = TextStyle {
            bold: true,
            hanyang_fallback_ink: true,
            ..sinmyeong.clone()
        };
        for (quote, source_left, substitute_left) in [("‘", 108.0, 811.0), ("’", 97.0, 93.0)] {
            // 측정이 쓰는 원본 전진(0.23em)이 맞춤의 칸이다.
            let cell = em
                * font_metrics_data::declared_original_glyph_advance_em(
                    "한양신명조",
                    false,
                    false,
                    quote.chars().next().unwrap(),
                )
                .expect("한양신명조 작은따옴표의 원본 전진");
            assert!(cell < em / 2.0, "원본 칸은 반각보다 좁다: {quote} {cell}");
            let wide_left = em * substitute_left / 1024.0;
            let (scale, shift) =
                canvas_cluster_fit(&sinmyeong, quote, cell, em, Some((wide_left, 1.0)), false)
                    .expect("원 칸보다 넓은 대체 글리프의 잉크 정렬");
            assert_eq!(scale, 1.0);
            assert!((wide_left + shift - em * source_left / 1024.0).abs() < 1e-9);
            assert_eq!(
                canvas_cluster_fit(
                    &bold_fallback,
                    quote,
                    cell,
                    em,
                    Some((wide_left, 1.0)),
                    false
                ),
                Some((scale, shift)),
                "윤곽만 굵어진 따옴표도 보통 굵기의 잉크 위치를 유지한다: {quote}",
            );
            // 원본 칸과 같은 전진의 프로그램(굴림 공급 환경)은 옮기지 않는다.
            assert_eq!(
                glyph_fit::hft_quote_ink_offset(&sinmyeong, quote, |_| Some((cell, wide_left))),
                None,
            );
        }
        for (style, quote) in [
            (sinmyeong.clone(), "“"),
            (
                TextStyle {
                    bold: true,
                    ..sinmyeong.clone()
                },
                "‘",
            ),
            (bold_fallback.clone(), "“"),
            (
                // 원본 HFT 메트릭으로 측정하지 않은 굵은 글자에는 원본 칸이 없다.
                TextStyle {
                    font_family: "한양신명조".into(),
                    metric_font_family: None,
                    ..bold_fallback.clone()
                },
                "‘",
            ),
            (
                TextStyle {
                    source_font_is_hft: false,
                    ..sinmyeong.clone()
                },
                "‘",
            ),
        ] {
            assert_eq!(
                glyph_fit::hft_quote_ink_offset(&style, quote, |em| Some((em, em * 0.8))),
                None,
            );
        }
        let ttf = TextStyle {
            source_font_is_hft: false,
            ..hft
        };
        assert_eq!(
            canvas_cluster_fit(&ttf, "“", em, em, Some((em / 2.0, 1.0)), false),
            None,
        );
        verified_font_glyph_ink_preserves_natural_width_without_explicit_fit();
    }

    #[test]
    fn distribution_spacing_does_not_resize_ascii_canvas_glyph() {
        let positive = TextStyle {
            fixed_glyph_advances: true,
            extra_char_spacing: 12.0,
            ..Default::default()
        };
        assert_eq!(
            canvas_cluster_fit(&positive, "a", 20.0, 8.0, None, true),
            Some((1.0, 0.0))
        );

        let negative = TextStyle {
            fixed_glyph_advances: true,
            extra_char_spacing: -3.0,
            ..Default::default()
        };
        assert_eq!(
            canvas_cluster_fit(&negative, "a", 5.0, 8.0, None, true),
            Some((0.625, 0.0))
        );
        assert_eq!(
            canvas_cluster_fit(&negative, "가", 5.0, 8.0, None, false),
            Some((0.625, 0.0))
        );
    }

    fn verified_font_glyph_ink_preserves_natural_width_without_explicit_fit() {
        for (layout, visual, extra, letter) in [
            (7.5, 15.0, 0.0, 0.0),
            (20.0, 8.0, 12.0, 0.0),
            (5.0, 8.0, -3.0, 0.0),
            (7.5, 15.0, 0.0, -7.5),
        ] {
            let style = TextStyle {
                preserve_glyph_ink: true,
                extra_char_spacing: extra,
                letter_spacing: letter,
                ..Default::default()
            };
            for pin_ascii in [false, true] {
                assert_eq!(
                    canvas_cluster_fit(&style, "가", layout, visual, None, pin_ascii),
                    None
                );
            }
        }
    }

    #[test]
    fn test_script_advance_scale_is_exact_identity_for_non_script() {
        // [#2771] 비첨자 배율이 **정확히 1.0** 이어야 기존 golden SVG 의
        // textLength 값이 비트 단위로 보존된다 (`x * 1.0` 은 IEEE-754 상
        // 반올림이 없는 항등 연산).
        let base = TextStyle {
            font_size: 20.0,
            ..Default::default()
        };
        assert_eq!(base.script_advance_scale(), 1.0);
        for advance in [0.0_f64, 6.2133, 1e-300, 1e300, f64::MIN_POSITIVE] {
            assert_eq!(
                (advance * base.script_advance_scale()).to_bits(),
                advance.to_bits(),
                "비첨자 advance 는 비트 단위로 불변이어야 함: {advance}"
            );
        }

        // [#5756] 첨자 run 의 레이아웃 advance 가 그리기 배율(0.7)로 측정되므로
        // fit 배율은 첨자에서도 항등(1.0)이다 — 0.7 을 또 곱하면 이중 축소.
        let sup = TextStyle {
            superscript: true,
            ..base.clone()
        };
        let sub = TextStyle {
            subscript: true,
            ..base.clone()
        };
        for style in [&sup, &sub] {
            assert_eq!(style.script_advance_scale(), 1.0);
            // 그리기 글꼴은 여전히 0.7 배 축소다.
            assert_eq!(style.script_draw_metrics(20.0, 0.0).0, 20.0 * 0.7);
        }
    }

    // [#7079] 합성 TAC 줄의 leading 은 호스트 문단의 글자 크기·문단 줄간격에서 나온다.
    // 글자모양 0번을 `font_size` px, 문단모양을 Percent `percent` 로 세운 스타일 세트.
    fn tac_styles(
        font_size: f64,
        percent: f64,
    ) -> (
        crate::renderer::style_resolver::ResolvedStyleSet,
        crate::renderer::style_resolver::ResolvedParaStyle,
    ) {
        let mut styles = crate::renderer::style_resolver::ResolvedStyleSet::default();
        let char_style = crate::renderer::style_resolver::ResolvedCharStyle {
            font_size,
            ..Default::default()
        };
        styles.char_styles.push(char_style);
        let para_style = crate::renderer::style_resolver::ResolvedParaStyle {
            line_spacing_type: crate::model::style::LineSpacingType::Percent,
            line_spacing: percent,
            ..Default::default()
        };
        (styles, para_style)
    }

    // [#2287] 저장 LINE_SEG 없는 빈 anchor 문단의 TAC 그림 줄 메트릭 합성.
    // [#7079] leading 은 문단의 글자모양에서 나오므로 실제 문서처럼 0번 글자모양을 단다.
    fn tac_picture_para(sizes_hu: &[(i32, i32)]) -> crate::model::paragraph::Paragraph {
        use crate::model::control::Control;
        let mut para = crate::model::paragraph::Paragraph::default();
        para.char_shapes
            .push(crate::model::paragraph::CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            });
        for (w, h) in sizes_hu {
            let mut pic = crate::model::image::Picture::default();
            pic.common.treat_as_char = true;
            pic.common.width = *w as u32;
            pic.common.height = *h as u32;
            para.controls.push(Control::Picture(Box::new(pic)));
        }
        para
    }

    #[test]
    fn test_tac_object_stack_single_picture_line() {
        // 590×387px 그림 1장 (미래부 정서분석 pi854 형상) — 1줄, 그림 높이.
        let para = tac_picture_para(&[(44222, 29069)]);
        let (styles, para_style) = tac_styles(20.0, 100.0);
        let lines =
            tac_object_stack_line_metrics(&para, 96.0, Some(661.0), &styles, Some(&para_style))
                .unwrap();
        assert_eq!(lines.len(), 1);
        assert!((lines[0].0 - hwpunit_to_px(29069, 96.0)).abs() < 0.01);
        // 100% 는 여분이 없다.
        assert_eq!(lines[0].1, 0.0);

        // [#7079] leading 은 호스트 문단의 글자·퍼센트에서 나온다.
        // 156060125 2쪽: 글자 20.0px · 150% → 10.0px (저장 사다리 752HU).
        let para_fsc = tac_picture_para(&[(44852, 29997)]);
        let (styles_fsc, ps_fsc) = tac_styles(20.0, 150.0);
        let fsc =
            tac_object_stack_line_metrics(&para_fsc, 96.0, Some(661.0), &styles_fsc, Some(&ps_fsc))
                .unwrap();
        assert!((fsc[0].0 - hwpunit_to_px(29997, 96.0)).abs() < 0.01);
        assert!((fsc[0].1 - 10.0).abs() < 0.01, "{:?}", fsc[0]);

        // 156596828 1쪽: 글자 16.0px · 160% → 9.6px (저장 사다리 720HU). 개체 높이가
        // 14배 작아도 같은 값이다 — leading 은 개체가 아니라 글자에서 나온다.
        let para_mafra = tac_picture_para(&[(10435, 2023)]);
        let (styles_mafra, ps_mafra) = tac_styles(16.0, 160.0);
        let mafra = tac_object_stack_line_metrics(
            &para_mafra,
            96.0,
            Some(661.0),
            &styles_mafra,
            Some(&ps_mafra),
        )
        .unwrap();
        assert!((mafra[0].0 - hwpunit_to_px(2023, 96.0)).abs() < 0.01);
        assert!((mafra[0].1 - 9.6).abs() < 0.01, "{:?}", mafra[0]);

        // 문단모양을 못 찾으면 종전대로 0 이다.
        let no_style =
            tac_object_stack_line_metrics(&para_fsc, 96.0, Some(661.0), &styles_fsc, None).unwrap();
        assert_eq!(no_style[0].1, 0.0);
    }

    #[test]
    fn test_tac_object_stack_wraps_by_width() {
        // 590px 그림 3장, 가용 661px — 줄당 1장씩 3줄 (농촌 S-OJT 스택 형상).
        let para = tac_picture_para(&[(44222, 29069); 3]);
        let (styles, para_style) = tac_styles(20.0, 150.0);
        let lines =
            tac_object_stack_line_metrics(&para, 96.0, Some(661.0), &styles, Some(&para_style))
                .unwrap();
        assert_eq!(lines.len(), 3);
        // leading 은 줄마다 같은 몫이다.
        assert!(lines.iter().all(|(_, ls)| (ls - 10.0).abs() < 0.01));
        // 300px 그림 2장, 가용 661px — 한 줄 수용.
        let para2 = tac_picture_para(&[(22000, 10000), (22000, 12000)]);
        let lines2 =
            tac_object_stack_line_metrics(&para2, 96.0, Some(661.0), &styles, Some(&para_style))
                .unwrap();
        assert_eq!(lines2.len(), 1);
        assert!((lines2[0].0 - hwpunit_to_px(12000, 96.0)).abs() < 0.01);
    }

    #[test]
    fn test_tac_object_stack_rejects_stored_ls_and_non_tac() {
        let (styles, para_style) = tac_styles(20.0, 150.0);
        // 저장 LINE_SEG 보유 문단 제외 (이중 계상 방지).
        let mut para = tac_picture_para(&[(44222, 29069)]);
        para.line_segs
            .push(crate::model::paragraph::LineSeg::default());
        assert!(tac_object_stack_line_metrics(
            &para,
            96.0,
            Some(661.0),
            &styles,
            Some(&para_style)
        )
        .is_none());
        // 비-TAC 그림 제외 (PageItem::Shape 오버레이 경로 유지).
        let mut para2 = tac_picture_para(&[(44222, 29069)]);
        if let crate::model::control::Control::Picture(pic) = &mut para2.controls[0] {
            pic.common.treat_as_char = false;
        }
        assert!(tac_object_stack_line_metrics(
            &para2,
            96.0,
            Some(661.0),
            &styles,
            Some(&para_style)
        )
        .is_none());
        // [#7079] 합성 tag seg 를 가진 문단은 높이 합성은 그대로(#2287) 두되 leading 은
        // 0 이다 — 그 seg 의 baseline 이 개체 배치의 근거라 leading 을 얹으면 개체가
        // 밀린다 (#6708 tac-img-02: 글자 264px → 158px).
        let mut para3 = tac_picture_para(&[(44222, 29069)]);
        para3.line_segs.push(crate::model::paragraph::LineSeg {
            tag: crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY,
            ..Default::default()
        });
        assert_eq!(
            tac_object_stack_line_leading_px(&para3, &styles, Some(&para_style)),
            0.0
        );
        let synth =
            tac_object_stack_line_metrics(&para3, 96.0, Some(661.0), &styles, Some(&para_style))
                .expect("합성 tag seg 문단도 높이 합성은 유지한다");
        assert!((synth[0].0 - hwpunit_to_px(29069, 96.0)).abs() < 0.01);
        assert_eq!(synth[0].1, 0.0);
    }

    #[test]
    fn test_source_line_metrics_reflow_when_text_height_is_implausible() {
        let max_fs = hwpunit_to_px(1000, 96.0);
        let raw_h = hwpunit_to_px(68800, 96.0);
        let (line_height, line_spacing) = corrected_line_metrics_for_source(
            raw_h,
            raw_h,
            0.0,
            max_fs,
            LineSpacingType::Percent,
            160.0,
            true,
            true,
        );

        assert!((line_height - max_fs).abs() < 0.01);
        assert!((line_spacing - max_fs * 0.6).abs() < 0.01);
    }

    #[test]
    fn test_source_line_metrics_keep_normal_stored_height() {
        let max_fs = hwpunit_to_px(1000, 96.0);
        let stored_h = hwpunit_to_px(3000, 96.0);
        let (line_height, line_spacing) = corrected_line_metrics_for_source(
            stored_h,
            stored_h,
            0.0,
            max_fs,
            LineSpacingType::Percent,
            160.0,
            true,
            false,
        );

        assert!((line_height - stored_h).abs() < 0.01);
        assert_eq!(line_spacing, 0.0);
    }

    #[test]
    fn test_source_line_metrics_preserve_intentional_tall_section_line() {
        let max_fs = hwpunit_to_px(1000, 96.0);
        let intentional_tall_line = hwpunit_to_px(55000, 96.0);

        assert!(!source_line_metrics_need_reflow(
            intentional_tall_line,
            intentional_tall_line,
            max_fs,
            LineSpacingType::Percent,
            160.0,
            true,
        ));
    }

    #[test]
    fn test_source_line_metrics_reflow_replaces_stale_baseline() {
        let max_fs = hwpunit_to_px(1000, 96.0);
        let stale_baseline = hwpunit_to_px(58480, 96.0);

        let baseline = corrected_line_baseline_for_source(stale_baseline, max_fs, true);

        assert!((baseline - max_fs * 0.85).abs() < 0.01);
        assert!(baseline < stale_baseline / 10.0);
    }

    #[test]
    fn test_structural_controls_mark_section_start() {
        assert!(controls_mark_section_start(&[
            Control::SectionDef(Box::default()),
            Control::ColumnDef(Default::default()),
        ]));
        assert!(!controls_mark_section_start(&[]));
    }

    /// [Task #1745] 텍스트 혼합 anchor: 표 geometry 로 wrap 띠 도출
    #[test]
    fn test_text_anchor_square_table_strip_derives_from_geometry() {
        use crate::model::control::Control;
        use crate::model::paragraph::{LineSeg, Paragraph};
        use crate::model::shape::TextWrap;
        use crate::model::table::Table;

        let mut table = Table::default();
        table.common.treat_as_char = false;
        table.common.text_wrap = TextWrap::Square;
        table.common.horizontal_offset = 0;
        table.common.width = 45002;
        table.common.margin.left = 283;
        table.common.margin.right = 283;

        let mut para = Paragraph::default();
        para.text = "■ 약사법 시행령 [별표 2]".to_string();
        para.line_segs.push(LineSeg {
            column_start: 0,
            segment_width: 48188,
            ..Default::default()
        });
        para.controls.push(Control::Table(Box::new(table)));

        // samples/task1745: cs=45568(=45002+283×2), sw=2620(=48188−45568)
        assert_eq!(text_anchor_square_table_strip(&para), Some((45568, 2620)));
    }

    /// [Task #1745] 표 단독 anchor(첫 seg 가 이미 wrap 띠) — None (기존 경로 유지)
    #[test]
    fn test_text_anchor_square_table_strip_none_for_table_only_anchor() {
        use crate::model::control::Control;
        use crate::model::paragraph::{LineSeg, Paragraph};
        use crate::model::shape::TextWrap;
        use crate::model::table::Table;

        let mut table = Table::default();
        table.common.treat_as_char = false;
        table.common.text_wrap = TextWrap::Square;
        table.common.width = 20000;

        // 표 단독 anchor: 첫 LINE_SEG 가 이미 띠 (cs>0)
        let mut para = Paragraph::default();
        para.text = " ".to_string();
        para.line_segs.push(LineSeg {
            column_start: 20600,
            segment_width: 27000,
            ..Default::default()
        });
        para.controls.push(Control::Table(Box::new(table.clone())));
        assert_eq!(text_anchor_square_table_strip(&para), None);

        // 텍스트 없는 anchor — None
        let mut para2 = Paragraph::default();
        para2.text = String::new();
        para2.line_segs.push(LineSeg {
            column_start: 0,
            segment_width: 48188,
            ..Default::default()
        });
        para2.controls.push(Control::Table(Box::new(table.clone())));
        assert_eq!(text_anchor_square_table_strip(&para2), None);

        // 띠 폭이 남지 않는 표(전폭) — None
        let mut wide = table.clone();
        wide.common.width = 48188;
        let mut para3 = Paragraph::default();
        para3.text = "제목".to_string();
        para3.line_segs.push(LineSeg {
            column_start: 0,
            segment_width: 48188,
            ..Default::default()
        });
        para3.controls.push(Control::Table(Box::new(wide)));
        assert_eq!(text_anchor_square_table_strip(&para3), None);
    }

    #[test]
    fn test_auto_number_counter() {
        let mut counter = AutoNumberCounter::new();
        assert_eq!(counter.increment(AutoNumberType::Picture), 1);
        assert_eq!(counter.increment(AutoNumberType::Picture), 2);
        assert_eq!(counter.increment(AutoNumberType::Table), 1);
        assert_eq!(counter.current(AutoNumberType::Picture), 2);
        assert_eq!(counter.current(AutoNumberType::Table), 1);
        counter.reset();
        assert_eq!(counter.current(AutoNumberType::Picture), 0);
    }

    #[test]
    fn test_format_number_digit() {
        assert_eq!(format_number(1, NumberFormat::Digit), "1");
        assert_eq!(format_number(123, NumberFormat::Digit), "123");
    }

    #[test]
    fn test_format_number_circled() {
        assert_eq!(format_number(1, NumberFormat::CircledDigit), "①");
        assert_eq!(format_number(10, NumberFormat::CircledDigit), "⑩");
        assert_eq!(format_number(20, NumberFormat::CircledDigit), "⑳");
        // 한/글 12.30 Mac은 ⑳ 다음을 ①로 돌린다.
        assert_eq!(format_number(21, NumberFormat::CircledDigit), "①");
    }

    #[test]
    fn test_format_number_roman() {
        assert_eq!(format_number(1, NumberFormat::RomanUpper), "I");
        assert_eq!(format_number(4, NumberFormat::RomanUpper), "IV");
        assert_eq!(format_number(9, NumberFormat::RomanUpper), "IX");
        assert_eq!(format_number(10, NumberFormat::RomanLower), "x");
        assert_eq!(format_number(14, NumberFormat::RomanLower), "xiv");
    }

    #[test]
    fn test_format_number_latin() {
        assert_eq!(format_number(1, NumberFormat::LatinUpper), "A");
        assert_eq!(format_number(26, NumberFormat::LatinUpper), "Z");
        // 한/글 12.30 Mac은 Z 다음을 A로 돌린다.
        assert_eq!(format_number(27, NumberFormat::LatinUpper), "A");
        assert_eq!(format_number(1, NumberFormat::LatinLower), "a");
    }

    /// [#3314] 굵기 접미사 face 의 base family 추출과 렌더 체인 삽입.
    #[test]
    fn test_base_family_without_weight_suffix() {
        assert_eq!(
            base_family_without_weight_suffix("Noto Serif KR Black").as_deref(),
            Some("Noto Serif KR")
        );
        assert_eq!(
            base_family_without_weight_suffix("나눔고딕 Bold").as_deref(),
            Some("나눔고딕")
        );
        assert_eq!(
            base_family_without_weight_suffix("경기천년제목 Light").as_deref(),
            Some("경기천년제목")
        );
        // 두 토큰 접미사 ("Extra Bold")
        assert_eq!(
            base_family_without_weight_suffix("Noto Sans KR Extra Bold").as_deref(),
            Some("Noto Sans KR")
        );
        // 접미사 없음 → None (체인 불변)
        assert_eq!(base_family_without_weight_suffix("맑은 고딕"), None);
        assert_eq!(base_family_without_weight_suffix("HY헤드라인M"), None);
        assert_eq!(base_family_without_weight_suffix("휴먼명조"), None);
        // 전체가 접미사 토큰뿐이면 벗기지 않는다
        assert_eq!(base_family_without_weight_suffix("Light"), None);
        // 렌더 체인: 요청 face → base → generic
        let chain = render_font_family_chain("Noto Serif KR Black");
        assert!(chain.starts_with("'Noto Serif KR Black','Noto Serif KR',"));
        let plain = render_font_family_chain("맑은 고딕");
        assert!(plain.starts_with("'맑은 고딕','Malgun Gothic'"));
        assert!(render_font_family_chain("Tom's Handwriting")
            .starts_with("'Tom\\'s Handwriting','Malgun Gothic'"));
        assert!(
            render_font_family_chain(r"Legacy\Face").starts_with(r"'Legacy\\Face','Malgun Gothic'")
        );

        // [#6171] `HYGothic` 이 빠지면 `『별표 7』`의 `『`(중고딕 run)이 Windows 에서
        // Malgun 으로 떨어진다. `HY중고딕`·`HYGothic-Medium` 은 DirectWrite 가 안 잡고
        // 접미사를 뗀 `HYGothic` 만 잡히므로, 두 이름 뒤에 반드시 와야 한다.
        assert_eq!(
            render_font_family_chain("한양중고딕"),
            format!(
                "'한양중고딕','HY Junggothic','HY중고딕','HYGothic','HYGothic-Medium','HCR Dotum','함초롬돋움',{}",
                generic_fallback("한양중고딕")
            )
        );
        assert_eq!(
            render_font_family_chain("HY중고딕"),
            format!(
                "'HY중고딕','HYGothic','HYGothic-Medium','HCR Dotum','함초롬돋움','Malgun Gothic',{}",
                generic_fallback("HY중고딕")
            )
        );

        // [#6171] 견고딕/견명조도 legacy name 뒤에 설치 face 이름이 와야 한다. 이 arm 이
        // 없으면 체인이 곧바로 generic 으로 떨어져 `HY견고딕` 설치본이 있어도 Malgun
        // Gothic 이 잡힌다 — 3146683 1쪽 `『별표 7』`의 `별표` 획 굵기 회귀.
        assert_eq!(
            render_font_family_chain("한양견고딕"),
            format!(
                "'한양견고딕','HY Gyeongothic','HY견고딕','HYGothic-Extra','HCR Dotum','함초롬돋움',{}",
                generic_fallback("한양견고딕")
            )
        );
        assert_eq!(
            render_font_family_chain("한양견명조"),
            format!(
                "'한양견명조','HY Gyeonmyeongjo','HY견명조','HYMyeongJo-Extra','HCR Batang','함초롬바탕',{}",
                generic_fallback("한양견명조")
            )
        );
        // 신명조도 같은 짝이다. 이 arm 이 없으면 체인이 `'한양신명조','Batang',…` 로
        // 떨어져 `HY신명조`(H2MJSM.TTF) 설치본을 건너뛴다 — 156573118 8쪽 텍스트 런 600개.
        // [#6263] 문서가 `HY…` 이름을 직접 쓰는 경우도 접미사를 뗀 이름이 앞에 와야
        // 한다. 한국어 이름·`-Medium` 원문은 Windows 에서 둘 다 안 잡힌다(실측 0px).
        assert!(render_font_family_chain("HY신명조").starts_with("'HY신명조','HYSinMyeongJo',"));
        assert!(render_font_family_chain("HY헤드라인M").starts_with("'HY헤드라인M','HYHeadLine',"));
        assert!(render_font_family_chain("HY그래픽M").starts_with("'HY그래픽M','HYGraphic',"));

        assert_eq!(
            render_font_family_chain("한양신명조"),
            format!(
                "'한양신명조','HY Sinmyeongjo','HYSinMyeongJo','HY신명조','HYSinMyeongJo-Medium',{}",
                generic_fallback("한양신명조")
            )
        );

        assert_eq!(
            canvas_font_family_chain("Noto Serif KR Black"),
            format!(
                "\"Noto Serif KR Black\", \"Noto Serif KR\", {}",
                generic_fallback("Noto Serif KR Black")
            )
        );
        // [#6171] studio(canvas) 축도 SVG 와 같은 별칭 표를 쓰므로 `HYGothic` 이 들어간다.
        assert_eq!(
            canvas_font_family_chain("HY중고딕"),
            format!(
                "\"HY중고딕\", \"HYGothic\", \"HYGothic-Medium\", \"HCR Dotum\", \"함초롬돋움\", \"Malgun Gothic\", {}",
                generic_fallback("HY중고딕")
            )
        );
        assert_eq!(
            canvas_font_family_chain("맑은 고딕"),
            format!("\"맑은 고딕\", {}", generic_fallback("맑은 고딕"))
        );

        let government = "정부상징 부처명_16040911,한컴바탕";
        assert!(render_font_family_chain(government).starts_with(
            "'정부상징 부처명_16040911','ROKG','ROKG R','대한민국정부상징체',\
             '대한민국정부상징체 R','ROKGR','한컴바탕',"
        ));
        assert!(canvas_font_family_chain(government).starts_with(
            "\"정부상징 부처명_16040911\", \"ROKG\", \"ROKG R\", \
             \"대한민국정부상징체\", \"대한민국정부상징체 R\", \"ROKGR\", \"한컴바탕\", "
        ));
    }

    #[test]
    fn test_generic_fallback() {
        let serif = "'Haansoft Batang','Batang','바탕','Nanum Myeongjo','AppleMyungjo','Noto Serif KR','Noto Serif CJK KR','HCR Batang','함초롬바탕','HCR Batang Ext','함초롬바탕 확장','HCR Batang ExtB','함초롬바탕 확장B','RHWP Old Hangul',serif,'Segoe UI Emoji','Noto Emoji','Noto Color Emoji'";
        let sans = "'Malgun Gothic','맑은 고딕','Apple SD Gothic Neo','HCR Dotum','함초롬돋움','Noto Sans KR ExtraLight','Noto Sans KR','Noto Sans CJK KR','Pretendard','HCR Batang','함초롬바탕','HCR Batang Ext','함초롬바탕 확장','HCR Batang ExtB','함초롬바탕 확장B','RHWP Old Hangul',sans-serif,'Segoe UI Emoji','Noto Emoji','Noto Color Emoji'";
        // Task #1224: ExtraLight 가 무거운 Noto 직전에 위치하는지 명시 검증
        assert!(sans.contains("'Noto Sans KR ExtraLight','Noto Sans KR'"));
        // [#4086] 하이픈 표기는 어떤 폰트와도 매칭되지 않는다 — 실제 패밀리명은
        // `HCR Batang ExtB` (HANBatangExtB.ttf name table nid1/lid0x409 실측).
        for chain in [serif, sans] {
            assert!(
                !chain.contains("Ext-B"),
                "죽은 하이픈 표기가 되살아났다: {chain}"
            );
            assert!(chain.contains("'HCR Batang ExtB'"));
            // PUA 원문자(U+F02B1~F02C4)의 소재는 **일반**이다. 목적이 드러나도록
            // 일반을 확장/확장B 앞에 둔다(담당 대역이 겹치지 않아 매칭 결과는 불변).
            let plain = chain.find("'HCR Batang','함초롬바탕'").expect("일반 항목");
            let ext = chain.find("'HCR Batang Ext'").expect("확장 항목");
            let extb = chain.find("'HCR Batang ExtB'").expect("확장B 항목");
            assert!(
                plain < ext && ext < extb,
                "체인 순서가 일반→확장→확장B 가 아니다"
            );
        }
        let mono = "'GulimChe','굴림체','D2Coding','Noto Sans Mono',monospace,'Segoe UI Emoji','Noto Emoji','Noto Color Emoji'";
        // 세리프 계열
        assert_eq!(generic_fallback("함초롬바탕"), serif);
        assert_eq!(generic_fallback("바탕"), serif);
        assert_eq!(generic_fallback("궁서"), serif);
        assert_eq!(generic_fallback("HY견명조"), serif);
        assert_eq!(generic_fallback("Times New Roman"), serif);
        assert_eq!(generic_fallback("Palatino Linotype"), serif);
        // KoPub바탕체는 이름에 "바탕체"가 들어가지만 고정폭 BatangChe가 아니라
        // 비례폭 본문/제목용 세리프 계열이다.
        assert_eq!(generic_fallback("KoPub바탕체 Light"), serif);
        assert_eq!(generic_fallback("KoPub바탕체 Medium"), serif);
        assert_eq!(generic_fallback("KoPub Batang Medium"), serif);
        // 산세리프 계열
        assert_eq!(generic_fallback("함초롬돋움"), sans);
        assert_eq!(generic_fallback("Arial"), sans);
        assert_eq!(generic_fallback("맑은 고딕"), sans);
        assert!(generic_fallback("KoPub돋움체 Light")
            .starts_with("'Noto Sans KR ExtraLight','Malgun Gothic'"));
        assert!(generic_fallback("KoPub Dotum Light")
            .starts_with("'Noto Sans KR ExtraLight','Malgun Gothic'"));
        // 고정폭 계열
        assert_eq!(generic_fallback("굴림체"), mono);
        assert_eq!(generic_fallback("바탕체"), serif);
        assert_eq!(generic_fallback("BatangChe"), serif);
        assert_eq!(generic_fallback("Courier New"), mono);
        assert_eq!(generic_fallback("D2Coding ligature"), mono);
        assert_eq!(generic_fallback("Noto Sans Mono"), mono);
        // 영문 세리프 (issue #616)
        assert_eq!(generic_fallback("Noto Serif CJK SC"), serif);
        assert_eq!(generic_fallback("Liberation Serif"), serif);
        assert_eq!(generic_fallback("Noto Serif KR"), serif);
        // "sans" 포함 폰트는 세리프로 분류되지 않음
        assert_eq!(generic_fallback("Liberation Sans"), sans);
        assert_eq!(generic_fallback("Noto Sans KR"), sans);
        // 빈 문자열
        assert_eq!(generic_fallback(""), sans);
    }

    #[test]
    fn boxed_pua_number_covers_hancom_square_digits() {
        assert_eq!(boxed_pua_number('\u{F02B1}'), Some(1));
        assert_eq!(boxed_pua_number('\u{F02BA}'), Some(10));
        assert_eq!(boxed_pua_number('\u{F02C4}'), Some(20));
        // [#6127] U+F02B0 = 네모 안 0 (2599643 실측 "②⓪⓪").
        assert_eq!(boxed_pua_number('\u{F02B0}'), Some(0));
        assert_eq!(boxed_pua_number('\u{F02AF}'), None);
        assert_eq!(boxed_pua_number('\u{F02C5}'), None);
        assert_eq!(boxed_pua_number('1'), None);
    }

    #[test]
    fn boxed_pua_char_overlap_promotes_only_implicit_square_border() {
        assert_eq!(
            boxed_pua_char_overlap_semantics(&['\u{F02B1}'], 0),
            Some((1, 3))
        );
        assert_eq!(
            boxed_pua_char_overlap_semantics(&['\u{F02C4}'], 0),
            Some((20, 3))
        );
        assert_eq!(
            boxed_pua_char_overlap_semantics(&['\u{F02B1}'], 1),
            Some((1, 1))
        );
        assert_eq!(
            boxed_pua_char_overlap_semantics(&['\u{F02B1}', '\u{F02B2}'], 0),
            None
        );
        assert_eq!(boxed_pua_char_overlap_semantics(&['1'], 0), None);
    }

    #[test]
    fn test_medium_weight_face() {
        use crate::renderer::style_resolver::is_medium_weight_face;
        assert!(is_medium_weight_face("HY중고딕"));
        assert!(is_medium_weight_face("신명 중고딕"));
        assert!(is_medium_weight_face("한양중고딕"));
        assert!(is_medium_weight_face("HY태고딕"));
        assert!(is_medium_weight_face("신명 태고딕"));
        assert!(!is_medium_weight_face("HY헤드라인M"));
        assert!(!is_medium_weight_face("돋움"));
        assert!(!is_medium_weight_face("바탕"));
        assert!(!is_medium_weight_face("맑은 고딕"));
        assert!(!is_medium_weight_face(""));
    }

    #[test]
    fn test_explicit_face_weight_hints() {
        let light = TextStyle {
            font_family: "KoPub돋움체 Light".to_string(),
            ..Default::default()
        };
        assert_eq!(light.css_font_weight(), Some("300"));

        let bold = TextStyle {
            font_family: "KoPub바탕체 Bold".to_string(),
            ..Default::default()
        };
        assert_eq!(bold.css_font_weight(), Some("bold"));
        assert!(bold.is_visually_bold());
    }

    #[test]
    fn test_format_number_hangul() {
        for (number, expected) in [(1, "ㄱ"), (2, "ㄴ"), (4, "ㄹ"), (14, "ㅎ")] {
            assert_eq!(format_number(number, NumberFormat::HangulJamo), expected);
        }
        assert_eq!(format_number(1, NumberFormat::HangulGaNaDa), "가");
        assert_eq!(format_number(2, NumberFormat::HangulGaNaDa), "나");
        assert_eq!(format_number(1, NumberFormat::HangulNumber), "일");
        assert_eq!(format_number(12, NumberFormat::HangulNumber), "십이");
    }

    fn jpeg_from_pixels(width: u32, height: u32, pixels: impl Fn(u32, u32) -> [u8; 3]) -> Vec<u8> {
        let mut img = RgbImage::new(width, height);
        for y in 0..height {
            for x in 0..width {
                img.put_pixel(x, y, Rgb(pixels(x, y)));
            }
        }

        let mut out = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Jpeg)
            .expect("encode jpeg");
        out
    }

    /// 메모가 다른 그림의 결과를 흘리지 않는다.
    #[test]
    fn different_images_keep_their_own_results() {
        let gray = jpeg_from_pixels(2, 2, |x, y| {
            let g = 120 + (x + y) as u8;
            [g, g, g]
        });
        let color = jpeg_from_pixels(2, 2, |x, y| {
            if (x + y) % 2 == 0 {
                [210, 48, 48]
            } else {
                [48, 110, 210]
            }
        });

        assert!(grayscale_jpeg_bytes_to_png_bytes(&gray).is_some());
        assert!(grayscale_jpeg_bytes_to_png_bytes(&color).is_none());
        // 순서를 바꿔도 각자의 결과가 나온다 (둘 다 메모에 들어간 뒤).
        assert!(grayscale_jpeg_bytes_to_png_bytes(&color).is_none());
        assert!(grayscale_jpeg_bytes_to_png_bytes(&gray).is_some());
    }

    #[test]
    fn grayscale_jpeg_is_normalized_to_png() {
        let jpeg = jpeg_from_pixels(2, 2, |x, y| {
            let g = 180 + (x + y) as u8;
            [g, g, g]
        });

        let png = grayscale_jpeg_bytes_to_png_bytes(&jpeg).expect("gray jpeg should normalize");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    }

    #[test]
    fn color_jpeg_keeps_jpeg_path() {
        let jpeg = jpeg_from_pixels(2, 2, |x, y| {
            if (x + y) % 2 == 0 {
                [220, 64, 64]
            } else {
                [64, 120, 220]
            }
        });

        assert!(grayscale_jpeg_bytes_to_png_bytes(&jpeg).is_none());
    }

    #[test]
    fn tiff_image_payload_is_normalized_to_png() {
        let mut img = RgbImage::new(2, 2);
        for y in 0..2 {
            for x in 0..2 {
                img.put_pixel(x, y, Rgb([32 + x as u8, 96 + y as u8, 160]));
            }
        }
        let mut tiff = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut tiff), ImageFormat::Tiff)
            .expect("encode tiff");

        let image = ImageNode::new(1, Some(tiff));
        let resolved = resolve_image_payload(&image).expect("tiff should resolve");

        assert_eq!(resolved.mime, "image/png");
        assert_eq!(resolved.kind, ResolvedImageKind::FormatConverted);
        assert!(resolved.data.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(!resolved.suppress_effects);
    }

    #[test]
    fn oversized_compact_bmp_is_rejected_before_layer_conversion() {
        let mut bmp = vec![0u8; 58];
        bmp[..2].copy_from_slice(b"BM");
        bmp[2..6].copy_from_slice(&58u32.to_le_bytes());
        bmp[10..14].copy_from_slice(&54u32.to_le_bytes());
        bmp[14..18].copy_from_slice(&40u32.to_le_bytes());
        bmp[18..22].copy_from_slice(&8193i32.to_le_bytes());
        bmp[22..26].copy_from_slice(&8193i32.to_le_bytes());
        bmp[26..28].copy_from_slice(&1u16.to_le_bytes());
        bmp[28..30].copy_from_slice(&8u16.to_le_bytes());
        bmp[30..34].copy_from_slice(&1u32.to_le_bytes());
        bmp[54..58].copy_from_slice(&[0, 1, 0, 1]);

        assert!(bmp_bytes_to_png_bytes(&bmp).is_none());
        assert!(resolve_image_payload(&ImageNode::new(1, Some(bmp))).is_none());
    }
}

crate::storage::clone_fields!(PatternFillInfo, {pattern_type, tile_size, pattern_color, background_color});
crate::storage::clone_fields!(GradientFillInfo, {gradient_type, angle, center_x, center_y, colors, positions});
