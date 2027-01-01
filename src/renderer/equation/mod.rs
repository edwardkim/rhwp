//! 한컴 수식 스크립트 파싱 및 렌더링
//!
//! 수식 스크립트(버전 6.0)를 토큰화하고 AST로 변환한 뒤 SVG로 렌더링한다.
//! 참조: openhwp/docs/hwpx/appendix-i-formula.md
//!
//! 명령 분기는 [`dispatch`] 가 가족으로 분류하고, [`parser`] 가 같은 핸들러로
//! 소비한다. 동작은 바꾸지 않는다. 모듈 지도는 `README.md`, 매뉴얼은
//! `mydocs/manual/equation_module.md`.

mod accent_outline;
mod advance_contract;
mod arrow_head_outline;
pub mod ast;
mod box_types;
mod brace_outline;
mod brace_recovery;
pub(crate) mod brace_stretch;
mod cache;
#[cfg(target_arch = "wasm32")]
pub mod canvas_render;
pub(crate) mod declared_frame;
pub(crate) mod dispatch;
pub(crate) mod document_alignment;
mod dot_geometry;
mod font_frame_22;
mod font_frame_metrics;
mod font_style_runs;
mod fraction_sup_frame;
mod hancom_eqn_metrics;
mod hancom_frame;
pub mod hancom_glyphs;
mod horizontal_brace_outline;
pub(crate) mod inline_box;
pub(crate) mod integral_outline;
pub(crate) mod multiplication_outline;
pub(crate) mod negation_geometry;
mod not_equal_geometry;
mod operator_outline;
mod script_fraction_frame;
pub use integral_outline::Command as GlyphOutlineCommand;
pub use negation_geometry::NegationGeometry;
pub(crate) mod document_script;
pub mod layout;
mod legacy_coordinate_plane;
mod legacy_glyphs;
pub(crate) mod legacy_hwpeq;
mod legacy_symbol_ink;
mod legacy_vertical_frame;
mod logical_font_frame;
pub mod parser;
pub(crate) mod produced_frame;
mod radical_line_frame;
pub(crate) mod radical_outline;
mod relation_arrow_outline;
mod relation_outline;
mod round_stretch;
mod stored_alignment_metrics;
pub mod svg_render;
pub mod symbols;
pub mod tokenizer;
mod uncached_flow_metrics;
mod variable_outline;

/// SVG·Canvas·Native Skia가 함께 쓰는 수식 글꼴 순서.
/// Latin Modern Math (LaTeX 설치 시) → STIX Two Text (Mac/STIX 설치 시) → STIX Two Math → Times New Roman (Windows 기본) → serif
/// Cambria Math 는 Windows 에서 "볼드 인상" 을 유발해 제외. Pretendard 는 산세리프라 수식 부적합으로 제외. (Task #280)
macro_rules! equation_font_family {
    () => {
        "'Latin Modern Math', 'STIX Two Text', 'STIX Two Math', 'Times New Roman', 'Times', serif"
    };
}
pub(crate) use equation_font_family;

/// 한글 수식은 수학 글꼴의 누락 글리프 대신 본문 명조 계열을 사용한다.
pub(crate) const CJK_EQUATION_FONT_FAMILY: &str = "Haansoft Batang, 한컴바탕, Batang, 바탕, serif";

pub(crate) fn text_has_cjk(text: &str) -> bool {
    text.chars().any(|ch| {
        matches!(ch,
        '\u{3000}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{AC00}'..='\u{D7AF}')
    })
}

/// 기본 글자보다 낮은 저장 수식 상자는 압축된 표시 프레임이다.
/// 일반 수식 높이에는 줄 여백이 포함될 수 있으므로 기존 글꼴 비율을 유지한다.
/// 압축 프레임에서는 배치 기준선과 모든 출력 backend가 같은 세로 비율을 쓴다.
pub(crate) fn stored_vertical_scale(height: f64, intrinsic_height: f64, font_size: f64) -> f64 {
    if height > 0.0 && height < font_size && intrinsic_height > 0.0 {
        height / intrinsic_height
    } else {
        1.0
    }
}

/// A Hancom linear glyph run paints at natural size while the stored object
/// advance still owns the following text. This is also observed after Hancom Save.
pub(crate) fn stored_horizontal_scale(width: f64, layout: &layout::LayoutBox) -> f64 {
    if hancom_glyphs::is_linear(layout) || layout.width <= 0.0 || width <= 0.0 {
        1.0
    } else {
        width / layout.width
    }
}

/// 원본 HFT 표시 face를 실제로 사용하는 수식만 같은 Print 종이 프레임으로 보낸다.
pub(crate) fn uses_original_hft_glyphs(layout: &layout::LayoutBox) -> bool {
    hancom_glyphs::used_font_families(layout).contains(legacy_glyphs::FONT_FAMILY)
}

/// 원본 HFT 단일 글줄의 표시 기준선을 논리 줄 프레임 안에 둔다.
/// 독립 한컴2024 정상 저장·Print의 네 크기·28개 문자/숫자/연산자와
/// A4/A5 대조에서 확인했다. 현대 face의 줄 프레임을 재사용하지 않는다.
/// 저장 개체 크기나 호스트 기준선은 그대로 두고 표시 글줄만 발행한다.
pub(crate) fn publish_original_hft_print_line(
    equation: &mut crate::renderer::render_tree::EquationNode,
) {
    // 2024 인쇄는 모든 수식을 방문한다. 구형 단일 글줄의 원점을 바꿀 때만
    // 이 노드의 배치 상자를 캐시에서 분리한다.
    let shared = equation.layout_box.as_ref();
    let fs = shared.font_size;
    if !legacy_glyphs::is_line(shared, fs) {
        return;
    }
    let Some((height, _)) = layout::legacy_logical_frame(shared, fs) else {
        return;
    };

    let value = std::sync::Arc::make_mut(&mut equation.layout_box);
    // HFT 논리 줄의 높이는 기존 측정 프레임이 소유한다. glyph의
    // 자연 text 기준선(80%)과 저장 호스트의 84% 기준선을 구분한다.
    value.y += height * 0.8 - value.baseline;
    // Native/Canvas와 SVG/PDF에 같은 원점으로 조정한 결과를 발행한다.
    equation.svg_content =
        svg_render::render_equation_svg(value, &equation.color_str, equation.font_size).into();
}

/// 수식 스크립트와 BaseUnit에서 레이아웃이 소비할 intrinsic HWPUNIT 크기를 계산한다.
pub fn intrinsic_size_hwp(script: &str, font_size: u32) -> (u32, u32) {
    let font_size_px = super::hwpunit_to_px(font_size.max(1) as i32, super::DEFAULT_DPI);
    let tokens = document_script::tokenize(script);
    let ast = parser::EqParser::for_document(tokens).parse();
    let layout = layout::EqLayout::new(font_size_px).layout(&ast);
    (
        super::px_to_hwpunit(layout.width, super::DEFAULT_DPI).max(1) as u32,
        super::px_to_hwpunit(layout.height, super::DEFAULT_DPI).max(1) as u32,
    )
}

/// 개체의 글꼴·버전을 아는 경로의 추정 배치. 스크립트만 받는 공개 추정과 메트릭은 같지만
/// 현대 문서의 PILE은 표시와 같은 행 수로 읽는다. 구형 수식은 공개 추정을 그대로 쓴다.
pub(crate) fn estimated_layout(
    equation: &crate::model::control::Equation,
    font_size_px: f64,
) -> layout::LayoutBox {
    let ast = if equation.reserves_empty_pile_rows() {
        document_script::parse(equation)
    } else {
        parser::EqParser::for_document(document_script::tokenize(&equation.script)).parse()
    };
    layout::EqLayout::for_estimate(equation, font_size_px).layout(&ast)
}

/// 추정 크기로 만든 개체 상자를 다시 알아보는 비교도 같은 값을 써야 한다. 생성·HML 왕복·
/// 저장 프레임 판정이 서로 다른 함수를 쓰면 rhwp가 만든 상자를 남의 상자로 오인한다.
pub(crate) fn estimated_size_hwp(equation: &crate::model::control::Equation) -> (u32, u32) {
    let font_size_px = super::hwpunit_to_px(equation.font_size.max(1) as i32, super::DEFAULT_DPI);
    let layout = estimated_layout(equation, font_size_px);
    (
        super::px_to_hwpunit(layout.width, super::DEFAULT_DPI).max(1) as u32,
        super::px_to_hwpunit(layout.height, super::DEFAULT_DPI).max(1) as u32,
    )
}

/// Legacy edits must produce the logical HFT frame used by their painter.
/// The modern editor's existing sizing contract remains unchanged.
pub(crate) fn edited_size_hwp(equation: &crate::model::control::Equation) -> (u32, u32) {
    if !uses_legacy_hft_metrics(equation) {
        return estimated_size_hwp(equation);
    }
    let ast = parser::EqParser::new(tokenizer::tokenize(&equation.script)).parse();
    let layout = layout::EqLayout::for_equation(equation, super::DEFAULT_DPI).layout(&ast);
    (
        super::px_to_hwpunit(layout.width, super::DEFAULT_DPI).max(1) as u32,
        super::px_to_hwpunit(layout.height, super::DEFAULT_DPI).max(1) as u32,
    )
}

/// 수학 글꼴 HYhwpEQ에는 한글 cmap이 없으므로 한글은 본문 대체 글꼴로 그린다.
/// 일반 수식의 저장 프레임과 보호된 크기는 유지한다. 독립 한컴 출력에서
/// 확인한 글자 줄·윗줄·단일 위첨자·BOX의 낡은 캐시만 논리 상자로 재발행한다.
/// 보호된 크기와 한글 대체가 없는 수식은 저장 상자 계약을 유지한다.
/// legacy HFT 글리프 메트릭 선택 자체는 이 물리 상자의 재조판 증거가 아니다.
/// 대체 경로는 폭·높이·기준선을 같은 AST에서 얻어 측정과 paint가 함께 소비한다.
pub(crate) fn flow_metrics_hwp(equation: &crate::model::control::Equation) -> (u32, u32, i32) {
    cache::flow_metrics(equation, compute_flow_metrics_hwp)
}

// 한 줄인 구형 수식은 저장된 전진과 높이가 호스트 글줄을 소유한다.
// 여러 줄은 한글 2024에서만 같은 선언 상자를 쓴다. 2020·2022는
// 자연 폭으로 앞 공백과 수식의 줄 소속을 다시 정한다.
fn retains_implicit_frame(equation: &crate::model::control::Equation, node: &ast::EqNode) -> bool {
    equation
        .implicit_source_frame
        .as_ref()
        .is_some_and(|source| {
            source.signature == equation.declared_frame_signature()
                && layout::supports_implicit_legacy(node, !source.legacy_layout)
        })
}

fn declared_flow_metrics(equation: &crate::model::control::Equation) -> (u32, u32, i32) {
    (
        equation.common.width,
        equation.common.height,
        (equation.common.height as i32).saturating_mul(i32::from(equation.baseline)) / 100,
    )
}

/// 다줄 수식의 저장 프레임은 줄마다 다른 자연 폭의 합성 결과가 아니다. 한글 2020 은 저장
/// 폭·높이·기준선으로 글줄을 놓고, 저장 폭을 넘는 줄은 상자 밖으로 그대로 그린다
/// (문서 #644 15쪽: 저장 363.7×107.1px, 가장 긴 줄은 376px).
fn retains_multiline_declared_frame(equation: &crate::model::control::Equation) -> bool {
    if equation.common.size_protect
        || equation.common.width == 0
        || equation.common.height <= equation.font_size
        || !(1..=100).contains(&equation.baseline)
        || !equation.uses_hyhwpeq_font() && !equation.uses_implicit_legacy_font()
        || !equation.script.contains('#')
        || !equation
            .script
            .chars()
            .any(|ch| matches!(ch, '\u{AC00}'..='\u{D7A3}'))
    {
        return false;
    }
    // 배치 결과에서는 줄바꿈이 정렬 행으로 바뀌므로 구문에서 확인한다.
    matches!(document_script::parse(equation).ungrouped(), ast::EqNode::Row(items)
        if items.iter().any(|item| matches!(item, ast::EqNode::Newline)))
}

fn compute_flow_metrics_hwp(equation: &crate::model::control::Equation) -> (u32, u32, i32) {
    if !equation.common.size_protect && equation.uses_implicit_legacy_font() {
        let ast = document_script::parse(equation);
        if retains_implicit_frame(equation, &ast) {
            return declared_flow_metrics(equation);
        }
        if layout::supports_implicit_legacy(&ast, true) {
            let frame = layout::EqLayout::for_equation(equation, super::DEFAULT_DPI).layout(&ast);
            return (
                super::px_to_hwpunit(frame.width, super::DEFAULT_DPI).max(1) as u32,
                super::px_to_hwpunit(frame.height, super::DEFAULT_DPI).max(1) as u32,
                super::px_to_hwpunit(frame.baseline, super::DEFAULT_DPI),
            );
        }
    }
    if declared_frame::retains_unpositioned_host_frame(equation)
        || equation.retains_legacy_source_frame()
    {
        return declared_flow_metrics(equation);
    }
    if retains_multiline_declared_frame(equation) {
        return declared_flow_metrics(equation);
    }
    if let Some(intrinsic) = layout::EqLayout::legacy_flow_layout(equation, super::DEFAULT_DPI) {
        return (
            super::px_to_hwpunit(intrinsic.width, super::DEFAULT_DPI).max(1) as u32,
            super::px_to_hwpunit(intrinsic.height, super::DEFAULT_DPI).max(1) as u32,
            super::px_to_hwpunit(intrinsic.baseline, super::DEFAULT_DPI),
        );
    }
    // 표시 내용이 없는 구문과 유효한 빈 템플릿은 다르다. 정상 한컴 저장본의
    // 인자 없는 PILE은 범위 밖 기준선을 가진 무효 캐시를 남기지만, 호스트의
    // 빈 글줄은 여전히 점유한다. 캐시를 표시 상자의 크기로 보정하지 않는다.
    if !equation.common.size_protect
        && !(0..=100).contains(&equation.baseline)
        && matches!(document_script::parse(equation), ast::EqNode::Empty)
    {
        return (0, 0, 0);
    }
    if let Some(metrics) = uncached_flow_metrics::metrics(equation) {
        return metrics;
    }
    // An HFT control's declared logical slot remains authoritative when its
    // CJK paint uses another face. Missing frames still need intrinsic sizing;
    // actual legacy edits refresh the slot in their producer, not during paint.
    let stored_legacy_frame = uses_legacy_hft_metrics(equation)
        && equation.common.width > 0
        && equation.common.height > 0;
    if !equation.common.size_protect
        && !stored_legacy_frame
        && equation.uses_hyhwpeq_font()
        && equation
            .script
            .chars()
            .any(|ch| matches!(ch, '\u{AC00}'..='\u{D7A3}'))
    {
        let ast = document_script::parse(equation);
        let intrinsic = layout::EqLayout::for_equation(equation, super::DEFAULT_DPI).layout(&ast);
        let font_frame = (equation.attr & 1 == 0 && equation.font_size > 0)
            .then(|| {
                logical_font_frame::metrics(
                    &intrinsic,
                    super::hwpunit_to_px(equation.font_size as i32, super::DEFAULT_DPI),
                )
            })
            .flatten();
        let (height, baseline) = font_frame.unwrap_or((intrinsic.height, intrinsic.baseline));
        (
            super::px_to_hwpunit(intrinsic.width, super::DEFAULT_DPI).max(1) as u32,
            super::px_to_hwpunit(height, super::DEFAULT_DPI).max(1) as u32,
            super::px_to_hwpunit(baseline, super::DEFAULT_DPI),
        )
    } else if let Some(metrics) = normalized_simple_math_metrics(equation) {
        metrics
    } else {
        (
            equation.common.width,
            equation.common.height,
            (f64::from(equation.common.height) * f64::from(equation.baseline) / 100.0).round()
                as i32,
        )
    }
}

/// 글자 줄·단일 위첨자·윗줄 및 기존 BOX의 논리 프레임 계약.
/// 복합 수식의 자연 글리프 높이를 유효한 저장 프레임과 동일시하지 않는다.
pub(crate) fn normalized_simple_math_metrics(
    equation: &crate::model::control::Equation,
) -> Option<(u32, u32, i32)> {
    simple_math_frame_metrics(equation, false)
}

/// 개체 상자와 기준선은 이미 현재 논리 프레임이고, 호스트 줄 캐시만 낡은 경우를 구분한다.
/// 별도 선언 프레임·크기 보호·미지원 복합 구조는 현재 프레임으로 재해석하지 않는다.
pub(crate) fn has_current_simple_math_frame(equation: &crate::model::control::Equation) -> bool {
    current_simple_math_metrics(equation).is_some()
}

/// 현재 저장 상자를 보존해도, 검증된 전진폭으로 다시 측정한 줄은 가로 캐시를 재확인한다.
/// 높이 캐시가 달라졌다는 이유만으로 미지원 복합 수식의 가로 분할까지 무효화하지 않는다.
pub(crate) fn current_simple_math_advance_was_remeasured(
    equation: &crate::model::control::Equation,
) -> bool {
    current_simple_math_metrics(equation)
        .is_some_and(|(width, _, _)| width != equation.common.width)
}

fn current_simple_math_metrics(
    equation: &crate::model::control::Equation,
) -> Option<(u32, u32, i32)> {
    if declared_frame::retains_unpositioned_host_frame(equation)
        || equation.retains_legacy_source_frame()
    {
        return None;
    }
    simple_math_frame_metrics(equation, true).filter(|(_, height, baseline)| {
        *height == equation.common.height
            && (i64::from(*baseline) - i64::from(*height) * i64::from(equation.baseline) / 100)
                .abs()
                <= 1
    })
}

fn simple_math_frame_metrics(
    equation: &crate::model::control::Equation,
    include_current: bool,
) -> Option<(u32, u32, i32)> {
    cache::frame_metrics(equation, include_current, compute_simple_math_frame_metrics)
}

fn compute_simple_math_frame_metrics(
    equation: &crate::model::control::Equation,
    include_current: bool,
) -> Option<(u32, u32, i32)> {
    crate::diagnostics::perf_counters::record_equation_frame_layout();
    // A valid legacy logical frame is shared by flow and HFT paint. Modern
    // simple-math cache normalization must not replace that stored owner;
    // editing refreshes the legacy frame before this query is called.
    if (uses_legacy_hft_metrics(equation)
        && equation.common.width > 0
        && equation.common.height > 0)
        || equation.common.size_protect
        || equation.attr & 1 != 0
        || equation.font_size == 0
        || !equation.uses_hyhwpeq_font()
    {
        return None;
    }
    let ast = document_script::parse(equation);
    let intrinsic = layout::EqLayout::for_equation(equation, super::DEFAULT_DPI).layout(&ast);
    let fs = super::hwpunit_to_px(equation.font_size.max(1) as i32, super::DEFAULT_DPI);
    if intrinsic.width <= 0.0
        || math_layout_has_line_break(&intrinsic)
        || logical_font_frame::dyad_font_line(&intrinsic, fs)
    {
        // DYAD 글자 줄의 저장 높이는 표시 글리프보다 큰 예약 영역일 수 있다.
        // paint가 보존하는 그 영역을 일반 글자 캐시 재발행으로 줄이지 않는다.
        return None;
    }
    if let Some(metrics) = stored_alignment_metrics::metrics(equation, &intrinsic) {
        return Some(metrics);
    }
    let single_box_line =
        simple_box_height(&intrinsic, fs).is_some() && is_simple_box_expression(&intrinsic);
    let font_frame = logical_font_frame::metrics(&intrinsic, fs);
    if !single_box_line && font_frame.is_none() {
        return None;
    }
    let (height, baseline) = font_frame.unwrap_or((intrinsic.height, intrinsic.baseline));
    let height = super::px_to_hwpunit(height, super::DEFAULT_DPI).max(1) as u32;
    if equation.common.height < height || (!include_current && equation.common.height == height) {
        return None;
    }
    // 원본의 선언 높이가 논리 글꼴 프레임과 한 격자 이내로만 차이나면
    // 이미 성립하는 호스트 줄 예약을 줄이지 않는다. 큰 낡은 상자는 종전처럼 재계산한다.
    if declared_frame::has_unpositioned_source_frame(equation)
        && equation.common.height.saturating_sub(height) <= 75
    {
        return None;
    }
    // 높이가 무효여도 미지원 구조의 폭까지 무효라고 추정하지 않는다.
    // 독립 한컴 전진폭을 확인한 일반 글자 줄만 paint와 같은 논리 폭으로 재발행한다.
    let width = if advance_contract::has_source_advances(&ast) {
        super::px_to_hwpunit(intrinsic.width, super::DEFAULT_DPI).max(1) as u32
    } else {
        equation.common.width
    };
    Some((
        width,
        height,
        super::px_to_hwpunit(baseline, super::DEFAULT_DPI),
    ))
}

fn math_layout_has_line_break(value: &layout::LayoutBox) -> bool {
    match &value.kind {
        layout::LayoutKind::Newline => true,
        layout::LayoutKind::Row(items) => items.iter().any(math_layout_has_line_break),
        layout::LayoutKind::Color { body, .. } | layout::LayoutKind::FontStyle { body, .. } => {
            math_layout_has_line_break(body)
        }
        _ => false,
    }
}

fn simple_box_height(value: &layout::LayoutBox, fs: f64) -> Option<f64> {
    match &value.kind {
        layout::LayoutKind::Decoration {
            kind: symbols::DecoKind::Box,
            body,
            ..
        } if (body.height - fs).abs() <= f64::EPSILON * fs * 4.0 => Some(value.height),
        layout::LayoutKind::Row(items) => items
            .iter()
            .filter_map(|item| simple_box_height(item, fs))
            .max_by(f64::total_cmp),
        layout::LayoutKind::Color { body, .. } | layout::LayoutKind::FontStyle { body, .. } => {
            simple_box_height(body, fs)
        }
        layout::LayoutKind::Decoration { body, .. }
        | layout::LayoutKind::Sqrt { body, .. }
        | layout::LayoutKind::Paren { body, .. } => simple_box_height(body, fs),
        layout::LayoutKind::Superscript { base, sup } => {
            simple_box_height(base, fs).or_else(|| simple_box_height(sup, fs))
        }
        layout::LayoutKind::Subscript { base, sub } => {
            simple_box_height(base, fs).or_else(|| simple_box_height(sub, fs))
        }
        layout::LayoutKind::SubSup { base, sub, sup } => simple_box_height(base, fs)
            .or_else(|| simple_box_height(sub, fs))
            .or_else(|| simple_box_height(sup, fs)),
        _ => None,
    }
}

/// BOX 여백을 소비하는 단일 표현식의 합성. 분수·배열·큰 연산자와
/// 다줄의 저장 논리 프레임을 공개 글꼴 자연 높이로 재정의하지 않는다.
fn is_simple_box_expression(value: &layout::LayoutBox) -> bool {
    match &value.kind {
        layout::LayoutKind::Row(items) => items.iter().all(is_simple_box_expression),
        layout::LayoutKind::Color { body, .. }
        | layout::LayoutKind::FontStyle { body, .. }
        | layout::LayoutKind::Decoration { body, .. }
        | layout::LayoutKind::Paren { body, .. } => is_simple_box_expression(body),
        layout::LayoutKind::Sqrt { body, index } => {
            is_simple_box_expression(body) && index.as_deref().is_none_or(is_simple_box_expression)
        }
        layout::LayoutKind::Superscript { base, sup } => {
            is_simple_box_expression(base) && is_simple_box_expression(sup)
        }
        layout::LayoutKind::Subscript { base, sub } => {
            is_simple_box_expression(base) && is_simple_box_expression(sub)
        }
        layout::LayoutKind::SubSup { base, sub, sup } => {
            is_simple_box_expression(base)
                && is_simple_box_expression(sub)
                && is_simple_box_expression(sup)
        }
        layout::LayoutKind::Text(_)
        | layout::LayoutKind::Number(_)
        | layout::LayoutKind::Symbol(_)
        | layout::LayoutKind::MathSymbol(_)
        | layout::LayoutKind::FontGlyph { .. }
        | layout::LayoutKind::HancomGlyphs(_)
        | layout::LayoutKind::Function(_)
        | layout::LayoutKind::Space(_)
        | layout::LayoutKind::Empty => true,
        _ => false,
    }
}

/// 버전이 없는 기존 수식은 한컴에서 HFT 메트릭으로 출력된다.
/// 명시적인 현대 버전과 다른 글꼴은 기존 경로를 유지한다.
pub(crate) fn uses_legacy_hft_metrics(equation: &crate::model::control::Equation) -> bool {
    equation.uses_legacy_display()
        || (equation.version_info.trim().is_empty()
            && equation.font_name.eq_ignore_ascii_case("HYhwpEQ"))
}

pub(crate) fn flow_width_hwp(equation: &crate::model::control::Equation) -> u32 {
    flow_metrics_hwp(equation).0
}

fn inline_horizontal_margins(equation: &crate::model::control::Equation) -> (i32, i32) {
    if equation.common.treat_as_char {
        (
            i32::from(equation.common.margin.left),
            i32::from(equation.common.margin.right),
        )
    } else {
        (0, 0)
    }
}

pub(crate) fn inline_advance_width_hwp(equation: &crate::model::control::Equation) -> i32 {
    let (left, right) = inline_horizontal_margins(equation);
    (flow_width_hwp(equation) as i32)
        .saturating_add(left)
        .saturating_add(right)
}

/// The composer reserves this slot including margins. Each painter consumes
/// its content box from those same margins; subsequent text keeps the slot advance.
pub(crate) fn inline_content_box(
    equation: &crate::model::control::Equation,
    slot: super::render_tree::BoundingBox,
    dpi: f64,
) -> super::render_tree::BoundingBox {
    let (left, right) = inline_horizontal_margins(equation);
    let left_px = super::hwpunit_to_px(left, dpi);
    let right_px = super::hwpunit_to_px(right, dpi);
    super::render_tree::BoundingBox::new(
        slot.x + left_px,
        slot.y,
        slot.width - left_px - right_px,
        slot.height,
    )
}

pub(crate) fn flow_height_hwp(equation: &crate::model::control::Equation) -> u32 {
    flow_metrics_hwp(equation).1
}

/// 줄 측정과 실제 인라인 원점이 같은 수식 기준선 거리를 소비한다.
/// 저장 기준선이 없는 입력만 실제 수식 메트릭으로 되돌아간다.
pub(crate) fn inline_baseline_px(
    equation: &crate::model::control::Equation,
    intrinsic: &layout::LayoutBox,
    dpi: f64,
) -> f64 {
    let (_, height, baseline) = flow_metrics_hwp(equation);
    if height > 0 && baseline > 0 && baseline <= height as i32 {
        super::hwpunit_to_px(baseline, dpi)
    } else {
        intrinsic.baseline
            * stored_vertical_scale(
                super::hwpunit_to_px(height as i32, dpi),
                intrinsic.height,
                super::hwpunit_to_px(equation.font_size as i32, dpi),
            )
    }
}

/// 글꼴 이름·버전·기준선이 모두 없는 옛 수식인지 판정한다. 한/글은 이 상자 위끝을 글줄
/// 기준선에 걸고, 줄 기준선은 줄 상자 비율이 아니라 글자 어센트로 정한다.
pub(crate) fn hangs_from_text_baseline(equation: &crate::model::control::Equation) -> bool {
    equation.common.treat_as_char && equation.baseline == 0 && equation.uses_implicit_legacy_font()
}

/// 글줄 기준선에서 수식 상자 위끝까지의 거리.
/// 글꼴 이름과 버전이 없는 옛 수식이 기준선 0을 저장했으면 한/글은 상자 위끝을 글 기준선에
/// 그대로 놓는다(문서 #639 64쪽 `bar{X}`: 글 기준선 273.6px, 막대 276.3px). 상자 안의 글자
/// 자리는 바뀌지 않으므로 paint 원점은 [`inline_baseline_px`] 를 계속 쓴다.
pub(crate) fn inline_box_ascent_px(
    equation: &crate::model::control::Equation,
    intrinsic: &layout::LayoutBox,
    dpi: f64,
) -> f64 {
    if hangs_from_text_baseline(equation) {
        0.0
    } else {
        inline_baseline_px(equation, intrinsic, dpi)
    }
}

/// 수식 노드가 소비하는 paint 조각. 측정 재생과 실제 paint가 같은 값을 공유한다.
///
/// [#10177] 배치 상자와 SVG 조각은 크고 배치가 고치지 않는다. 캐시에서 꺼낼 때도, 노드를
/// 복제할 때도 복제하지 않도록 나눠 쓴다.
#[derive(Debug, Clone)]
pub(crate) struct PaintParts {
    pub(crate) layout_box: std::sync::Arc<layout::LayoutBox>,
    pub(crate) color_str: String,
    pub(crate) svg_content: std::sync::Arc<str>,
}

/// 문서 스크립트를 paint 원점까지 배치한 상자와 SVG 조각으로 만든다.
pub(crate) fn paint_parts(equation: &crate::model::control::Equation, dpi: f64) -> PaintParts {
    cache::paint_parts(equation, dpi, compute_paint_parts)
}

fn compute_paint_parts(equation: &crate::model::control::Equation, dpi: f64) -> PaintParts {
    let ast = document_script::parse(equation);
    let layout_box = layout_for_paint(equation, &ast, dpi);
    let color_str = svg_render::eq_color_to_svg(equation.color);
    let svg_content = svg_render::render_equation_svg(
        &layout_box,
        &color_str,
        super::hwpunit_to_px(equation.font_size as i32, dpi),
    );
    PaintParts {
        layout_box: std::sync::Arc::new(layout_box),
        color_str,
        svg_content: svg_content.into(),
    }
}

/// 줄이 소비한 수식 프레임에 공통 paint 원점을 연결한다.
/// DYAD 글자 줄은 이미 배치한 예약 프레임 안의 자연 glyph 원점을 유지한다.
pub(crate) fn layout_for_paint(
    equation: &crate::model::control::Equation,
    ast: &ast::EqNode,
    dpi: f64,
) -> layout::LayoutBox {
    let mut result = layout::EqLayout::for_equation(equation, dpi).layout(ast);
    if retains_implicit_frame(equation, ast) {
        legacy_coordinate_plane::project_implicit_rows(
            &mut result,
            super::hwpunit_to_px(equation.common.width as i32, dpi),
        );
        legacy_coordinate_plane::project_implicit_fraction_heights(
            &mut result,
            super::hwpunit_to_px(equation.common.height as i32, dpi),
        );
        return result;
    }
    let declared_width = super::hwpunit_to_px(equation.common.width as i32, dpi);
    if equation.retains_legacy_source_frame()
        && !legacy_coordinate_plane::exceeds_declared_width(&result, declared_width)
    {
        // 원본 저장 상자를 가진 옛 수식은 첨자·분수·괄호가 있어도 식 전체의 전진을
        // 선언 폭에 맞춘다. 단일 글줄은 layout 이 이미 같은 폭으로 투영했다.
        if document_script::starts_with_font_switch(&equation.script) {
            legacy_coordinate_plane::reserve_leading_font_switch(&mut result);
        }
        legacy_coordinate_plane::project_implicit_rows(&mut result, declared_width);
        // 첨자 없는 단일 글줄·분수는 이미 자기 논리 프레임에 놓였다. 확인하지 않은 구조는
        // 아래의 선언 기준선 배치를 그대로 쓴다.
        if legacy_vertical_frame::place(
            &mut result,
            super::hwpunit_to_px(equation.common.height as i32, dpi),
        ) {
            return result;
        }
    }
    let fs = super::hwpunit_to_px(equation.font_size as i32, dpi);
    if ((declared_frame::retains_unpositioned_host_frame(equation)
        && (is_simple_box_expression(&result)
            || logical_font_frame::metrics_at_dpi(&result, fs, dpi).is_some()))
        || ((declared_frame::has_unpositioned_source_frame(equation)
            // 독립 한컴 재저장·Print의 작은 4·6px 글줄도 선언 상자 안에서
            // 자연 원점부터 표시한다. 원본 줄이 이미 계산된 경우에도 동일하다.
            || matches!(font_frame_metrics::logical_size_at_dpi(result.font_size, dpi), Some(4 | 6)))
            && equation.uses_hyhwpeq_font()
            && equation.common.treat_as_char
            && is_simple_box_expression(&result)
            && equation.common.height > equation.font_size
            && flow_metrics_hwp(equation) == declared_flow_metrics(equation)))
        && (equation.common.size_protect
            || result.width <= super::hwpunit_to_px(equation.common.width as i32, dpi))
    {
        // 표시를 담는 선언 상자는 자연 원점을 보존한다. 반대로 현재 수식
        // 전진도 수용하지 못하는 저장 상자는 표시 기준선의 근거가 아니다.
        // 호스트 예약은 그대로 두고 일반 기준선 투영으로 표시만 정렬한다.
        return result;
    }
    if uses_legacy_hft_metrics(equation) && layout::legacy_logical_frame(&result, fs).is_some() {
        // HFT 논리 글줄은 layout이 이미 내부 표시 원점을 확정했다.
        // 저장 기준선 비율은 바깥 호스트 상자가 소비하므로 이를 내부 glyph에
        // 다시 적용하면 기준선만 편집해도 같은 수식 프로그램이 이동한다.
        return result;
    }
    let scale = stored_vertical_scale(
        super::hwpunit_to_px(flow_height_hwp(equation) as i32, dpi),
        result.height,
        fs,
    );
    if scale == 1.0
        && equation.uses_hyhwpeq_font()
        && logical_font_frame::dyad_font_line(&result, fs)
    {
        // bbox는 이미 저장 예약 프레임의 기준선으로 배치됐다. 자연 glyph를
        // 본문 기준선에 다시 맞추면 큰 예약 프레임 안의 위쪽 배치가 사라진다.
        return result;
    }
    // The editor's unmeasured compound frames use a nominal 85% host
    // baseline. Hancom Print paints their math at the natural frame origin;
    // the nominal percentage only reserves the inline line. Confirm the
    // producer's complete frame before using this contract.
    let leading_integral = matches!(&result.kind, layout::LayoutKind::Row(items)
        if items.first().is_some_and(|item| matches!(&item.kind,
            layout::LayoutKind::SubSup { base, .. }
                if matches!(&base.kind, layout::LayoutKind::MathSymbol(symbol) if symbol == "∫"))));
    let has_multiline_lower_script = |node: &ast::EqNode| {
        matches!(node.ungrouped(), ast::EqNode::SubSup { sub, .. }
            if matches!(sub.ungrouped(), ast::EqNode::Row(items)
                if items.iter().any(|item| matches!(item, ast::EqNode::Newline))))
    };
    let multiline_lower_script = match ast.ungrouped() {
        ast::EqNode::Row(items) => items.iter().any(has_multiline_lower_script),
        node => has_multiline_lower_script(node),
    };
    if equation.uses_hyhwpeq_font()
        && equation.common.treat_as_char
        && !equation.common.size_protect
        && equation.baseline == 85
        && (leading_integral || !is_simple_box_expression(&result))
        && {
            let (width, height, baseline) = flow_metrics_hwp(equation);
            let (_, _, declared_baseline) = declared_flow_metrics(equation);
            width == equation.common.width
                && height == equation.common.height
                && baseline.abs_diff(declared_baseline) <= 1
        }
        && (multiline_lower_script
            || (equation.common.width, equation.common.height) == estimated_size_hwp(equation))
    {
        // When the producer's nominal frame starts with a two-limit integral,
        // its generic baseline is the large operator's baseline, not the
        // ordinary math run's baseline. Hancom 2020 and 2024 both preserve the
        // nominal frame and paint the body at its mathematical axis.
        if leading_integral {
            let producer = layout::EqLayout::for_estimate(equation, fs).layout(ast);
            result.y = producer.baseline - fs * layout::AXIS_HEIGHT - result.baseline;
        }
        return result;
    }
    let top_level = match ast.ungrouped() {
        ast::EqNode::Row(items) => items.as_slice(),
        node => std::slice::from_ref(node),
    };
    // 한컴은 여러 줄의 CASES가 저장된 폭과 높이를 모두 벗어나면
    // 줄의 예약 상자는 유지하고 수식은 상자의 위쪽 원점부터 그린다.
    // 이전 상자의 기준선에 투영하면 첫 행의 위첨자가 본문 위에서 잘린다.
    if scale == 1.0
        && equation.uses_hyhwpeq_font()
        && !uses_legacy_hft_metrics(equation)
        && equation.common.treat_as_char
        && !equation.common.size_protect
        && equation.common.width > 0
        && equation.common.height > 0
        && super::px_to_hwpunit(result.width, dpi).max(0) as u32 > equation.common.width
        && super::px_to_hwpunit(result.height, dpi).max(0) as u32 > equation.common.height
        && top_level
            .iter()
            .any(|node| matches!(node.ungrouped(), ast::EqNode::Cases { rows } if rows.len() > 1))
    {
        return result;
    }
    // FROM/TO limit notation can retain an operator-only saved HWP frame.
    // Hancom paints the two-limit expression from the natural frame origin
    // even when its upper/lower limits exceed that nominal inline box.
    let first = top_level.first().map(ast::EqNode::ungrouped);
    if equation.uses_hyhwpeq_font()
        && equation.common.treat_as_char
        && !equation.common.size_protect
        && matches!(first, Some(ast::EqNode::BigOp { symbol, sub: Some(_), sup: Some(_) })
            if symbol == "∑" || symbol == "∏")
        && result.height > super::hwpunit_to_px(equation.common.height as i32, dpi)
        && document_script::contains_command_candidate(&equation.script, b"FROM")
        && document_script::contains_command_candidate(&equation.script, b"TO")
    {
        let tokens = document_script::tokenize(&equation.script);
        if ["FROM", "TO"].iter().all(|name| {
            tokens.iter().any(|token| {
                token.ty == tokenizer::TokenType::Command && token.value.eq_ignore_ascii_case(name)
            })
        }) {
            return result;
        }
    }
    result.y = inline_baseline_px(equation, &result, dpi) / scale - result.baseline;
    result
}

/// 측정한 한글 전진폭을 그대로 글자 원점에 적용한다. 글리프 자체 크기는 바꾸지 않는다.
/// CJK가 아닌 문자는 기존 추정 폭을 보존한다.
pub(crate) fn positioned_cjk_text(text: &str, font_size: f64, width: f64) -> Vec<(char, f64)> {
    let count = text
        .chars()
        .filter(|ch| text_has_cjk(&ch.to_string()))
        .count();
    let other_width: f64 = text
        .chars()
        .filter(|ch| !text_has_cjk(&ch.to_string()))
        .map(|ch| layout::estimate_text_width(&ch.to_string(), font_size, false))
        .sum();
    let advance = if count > 0 {
        (width - other_width) / count as f64
    } else {
        0.0
    };
    let mut x = 0.0;
    text.chars()
        .map(|ch| {
            let origin = x;
            x += if text_has_cjk(&ch.to_string()) {
                advance
            } else {
                layout::estimate_text_width(&ch.to_string(), font_size, false)
            };
            (ch, origin)
        })
        .collect()
}
