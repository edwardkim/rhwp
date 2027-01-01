//! 수식 Skia의 실제 face 선택·텍스트 표시와 늘인 괄호 표시.
use super::super::font_lookup::{
    declared_family_candidates, match_supplied_family, match_system_family_style,
    resolve_typeface_for_character, select_typeface_for_character, text_family_candidates,
    typeface_candidates_for_families, CandidateRequest, TypefaceCandidate,
};
use super::{stroke_paint, EquationFonts, EQ_FONT_FAMILY};
use skia_safe::{font, paint, Canvas, Color, Font, FontStyle, Paint, PathBuilder, Typeface};
use std::rc::Rc;

use crate::renderer::equation::hancom_glyphs::GlyphRun;

/// generic `serif`의 실제 이름. 글꼴 조회는 설치된 이름만 찾으므로 브라우저가 generic으로 얻는 명조를 직접 적는다.
/// Times New Roman과 전진이 같은 Liberation Serif·Tinos가 먼저고, 글자 범위가 넓은 FreeSerif·DejaVu Serif가 뒤다.
const SERIF_FAMILIES: [&str; 4] = ["Liberation Serif", "Tinos", "FreeSerif", "DejaVu Serif"];
/// 한글 수식의 `serif`.
const CJK_SERIF_FAMILIES: [&str; 4] = [
    "AppleMyungjo",
    "Noto Serif KR",
    "Noto Serif CJK KR",
    "Nanum Myeongjo",
];

pub(super) fn draw_text(
    canvas: &Canvas,
    fonts: &EquationFonts<'_>,
    text: &str,
    x: f64,
    baseline_y: f64,
    font_size: f64,
    italic: bool,
    bold: bool,
    color: Color,
    centered: bool,
) {
    draw_text_with_family(
        canvas, fonts, text, x, baseline_y, font_size, italic, bold, color, centered, None,
    );
}

pub(super) fn draw_text_with_family(
    canvas: &Canvas,
    fonts: &EquationFonts<'_>,
    text: &str,
    x: f64,
    baseline_y: f64,
    font_size: f64,
    italic: bool,
    bold: bool,
    color: Color,
    centered: bool,
    explicit_family: Option<&str>,
) {
    if text.is_empty() {
        return;
    }
    let chain = equation_typeface_chain(fonts, text, italic, bold, explicit_family);
    let style = equation_font_style(text, italic, bold);
    // Preserve shaping within consecutive characters using the same face. Use
    // these exact runs for measurement and paint, including centered symbols.
    let mut runs: Vec<(Option<Typeface>, bool, String)> = Vec::new();
    for ch in text.chars() {
        let (ch, face, slanted) = resolve_glyph(fonts, &chain, ch, style);
        let id = face.as_ref().map(Typeface::unique_id);
        if let Some((_, _, run)) = runs.last_mut().filter(|(previous, previous_slanted, _)| {
            previous.as_ref().map(Typeface::unique_id) == id && *previous_slanted == slanted
        }) {
            run.push(ch);
        } else {
            runs.push((face, slanted, ch.to_string()));
        }
    }
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(paint::Style::Fill);
    paint.set_color(color);
    let runs: Vec<_> = runs
        .into_iter()
        .map(|(typeface, slanted, text)| {
            let skew = synthetic_skew(slanted, typeface.as_ref());
            let mut face = typeface
                .map(|typeface| {
                    Font::new(
                        super::super::pdf_fonts::for_output(
                            fonts.pdf_fonts,
                            fonts.font_mgr,
                            typeface,
                        ),
                        font_size as f32,
                    )
                })
                .unwrap_or_default();
            face.set_size(font_size as f32);
            face.set_edging(font::Edging::AntiAlias);
            // 수식 변수의 소수점 전진을 유지하고, 본문과 같은 표본화가 필요한 글자만 구분한다.
            if !uses_text_sampling(fonts, &text, explicit_family, canvas, font_size) {
                face.set_hinting(skia_safe::FontHinting::None);
                face.set_subpixel(true);
            }
            face.set_skew_x(skew);
            let (width, _) = face.measure_str(&text, Some(&paint));
            (face, text, f64::from(width))
        })
        .collect();
    let mut draw_x = if centered {
        x - runs.iter().map(|(_, _, width)| width).sum::<f64>() / 2.0
    } else {
        x
    };
    for (face, text, width) in runs {
        canvas.draw_str(&text, (draw_x as f32, baseline_y as f32), &face, &paint);
        draw_x += width;
    }
}

fn uses_text_sampling(
    fonts: &EquationFonts<'_>,
    text: &str,
    explicit_family: Option<&str>,
    canvas: &Canvas,
    font_size: f64,
) -> bool {
    use crate::renderer::equation::{self, hancom_glyphs::LEGACY_FAMILY, CJK_EQUATION_FONT_FAMILY};

    if equation::text_has_cjk(text) {
        return true;
    }
    match explicit_family {
        // 미분 기호는 한컴바탕에서 빌려도 수식의 소수점 위치를 유지한다.
        // 본문 힌팅을 적용하면 작은 프라임의 아래 획이 굵어진다.
        Some(CJK_EQUATION_FONT_FAMILY) => text != "′",
        Some(LEGACY_FAMILY) if matches!(text, "(" | ")") => {
            // 한컴 2020 Type3 둥근괄호 중앙 획의 가로 두께는 80/1,000em이다.
            // 장평·화면 배율을 적용한 획이 한 화소보다 얇은 대체 글자에만 힌팅을 쓴다.
            const STEM_EM: f64 = 80.0 / 1000.0;
            let matrix = canvas.local_to_device_as_3x3();
            let scale = f64::from(matrix.scale_x().hypot(matrix.skew_y()));
            let glyph = if text == "(" { '(' } else { ')' };
            font_size * scale * STEM_EM < 1.0 && !source_face_covers(fonts, LEGACY_FAMILY, glyph)
        }
        // 위첨자에 쓰이는 일반 별표는 본문처럼 표본화한다. 수학 연산자 ∗(U+2217)는 제외한다.
        None if text == "*" => true,
        // 그리스 문자와 속이 빈 삼각형의 명령 전진은 원 글꼴에서 이미 구했다.
        None => {
            text == "△"
                || text
                    .chars()
                    .all(|ch| matches!(ch, '\u{1d6e2}'..='\u{1d71b}') && ch.is_alphabetic())
        }
        _ => false,
    }
}

/// 수식 글꼴에 없는 문자는 본문처럼 플랫폼의 실제 글리프를 찾는다. 수학 기울임 변수는 그것도 없으면 같은
/// 변수의 보통 문자를 기울임체로, 빼기 기호는 하이픈으로 그린다. 사설 영역 문자와 끝내 없는 문자만 첫
/// 글꼴의 빈 상자가 된다.
/// 돌려주는 값은 그릴 문자, face, 기울임체로 그릴지다.
fn resolve_glyph(
    fonts: &EquationFonts<'_>,
    chain: &[TypefaceCandidate],
    character: char,
    style: FontStyle,
) -> (char, Option<Typeface>, bool) {
    let find = |chain: &[TypefaceCandidate], character, style| {
        resolve_typeface_for_character(
            chain,
            character,
            fonts.font_mgr,
            style,
            fonts.custom_typefaces,
            fonts.bundled_typefaces,
            fonts.font_selection,
        )
        .map(|candidate| candidate.typeface.clone())
    };
    if let Some(face) = find(chain, character, style) {
        return (character, Some(face), false);
    }
    if let Some((plain, bold)) = crate::renderer::equation::layout::plain_variable(character) {
        let text = plain.to_string();
        let chain = equation_typeface_chain(fonts, &text, true, bold, None);
        if let Some(face) = find(&chain, plain, equation_font_style(&text, true, bold)) {
            return (plain, Some(face), true);
        }
    }
    if character == '−' {
        if let Some(face) = find(chain, '-', style) {
            return ('-', Some(face), false);
        }
    }
    let first = chain.first().map(|candidate| candidate.typeface.clone());
    (character, first, false)
}

/// 기울임체가 필요한 글리프를 직립 face로 그릴 때만 합성 기울임을 준다.
fn synthetic_skew(slanted: bool, face: Option<&Typeface>) -> f32 {
    if slanted && face.is_some_and(|face| !face.is_italic()) {
        crate::renderer::text_transform::SYNTHETIC_ITALIC_SKEW as f32
    } else {
        0.0
    }
}

/// 수식의 한글은 SVG/Canvas와 같이 정체로 쓴다.
fn equation_font_style(text: &str, italic: bool, bold: bool) -> FontStyle {
    match (
        bold,
        italic && !crate::renderer::equation::text_has_cjk(text),
    ) {
        (true, true) => FontStyle::bold_italic(),
        (true, false) => FontStyle::bold(),
        (false, true) => FontStyle::italic(),
        (false, false) => FontStyle::normal(),
    }
}

/// Build the same character fallback ladder for measured text and positioned
/// Hancom glyphs. Face selection is shared; positioned runs never remeasure it.
fn equation_typeface_chain(
    fonts: &EquationFonts<'_>,
    text: &str,
    italic: bool,
    bold: bool,
    explicit_family: Option<&str>,
) -> Rc<Vec<TypefaceCandidate>> {
    // 수식의 한글은 SVG/Canvas와 같은 명조 대체 글꼴과 정체 스타일을 쓴다.
    let has_cjk = crate::renderer::equation::text_has_cjk(text);
    let family = explicit_family.unwrap_or(if has_cjk {
        crate::renderer::equation::CJK_EQUATION_FONT_FAMILY
    } else {
        EQ_FONT_FAMILY
    });
    let font_style = equation_font_style(text, italic, bold);
    fonts.font_selection.candidates(
        CandidateRequest::Equation { has_cjk },
        family,
        font_style,
        || build_equation_chain(fonts, family, has_cjk, font_style),
    )
}

fn build_equation_chain(
    fonts: &EquationFonts<'_>,
    family: &str,
    has_cjk: bool,
    font_style: FontStyle,
) -> Vec<TypefaceCandidate> {
    let mut families: Vec<String> = family
        .split(',')
        .map(|name| name.trim().trim_matches('\'').to_owned())
        .collect();
    let postscript_requests = families.clone();
    // Resolve the list's trailing `serif` before general body fallbacks.
    let serif = if has_cjk {
        CJK_SERIF_FAMILIES
    } else {
        SERIF_FAMILIES
    };
    families.extend(serif.map(str::to_owned));
    for fallback in text_family_candidates("") {
        if !families.contains(&fallback) {
            families.push(fallback);
        }
    }
    typeface_candidates_for_families(
        fonts.font_mgr,
        fonts.system_families,
        fonts.custom_typefaces,
        fonts.bundled_typefaces,
        &families,
        &postscript_requests,
        font_style,
    )
}

/// 원 수식 face로 쓸 수 있는 실제 프로그램. 이 목록에 글리프가 있어야 원 코드를 그린다.
fn source_face_candidates(fonts: &EquationFonts<'_>, family: &str) -> Rc<Vec<TypefaceCandidate>> {
    fonts.font_selection.candidates(
        CandidateRequest::EquationSource,
        family,
        FontStyle::normal(),
        || build_source_face_candidates(fonts, family),
    )
}

fn build_source_face_candidates(fonts: &EquationFonts<'_>, family: &str) -> Vec<TypefaceCandidate> {
    // Keep an installed/supplied original face first, including its regular
    // metrics. Only missing characters enter the equation fallback ladder.
    let original = match_supplied_family(fonts.custom_typefaces, family, FontStyle::normal())
        .or_else(|| match_supplied_family(fonts.bundled_typefaces, family, FontStyle::normal()))
        .or_else(|| {
            match_system_family_style(
                fonts.font_mgr,
                fonts.system_families,
                family,
                FontStyle::normal(),
            )
        });
    let mut primary = original
        .into_iter()
        .map(|typeface| TypefaceCandidate::primary(typeface, "hancomEquation"))
        .collect::<Vec<_>>();
    // 같은 원 family의 한글·영문 분리 프로그램도 다른 family보다 먼저 쓴다.
    // 생성된 legacy fallback을 원 프로그램으로 취급해 private code 해석을 건너뛰지 않는다.
    let families = declared_family_candidates(family);
    for candidate in typeface_candidates_for_families(
        fonts.font_mgr,
        fonts.system_families,
        fonts.custom_typefaces,
        fonts.bundled_typefaces,
        &families,
        &families,
        FontStyle::normal(),
    ) {
        if candidate.source != "legacy"
            && !primary
                .iter()
                .any(|existing| existing.typeface.unique_id() == candidate.typeface.unique_id())
        {
            primary.push(candidate);
        }
    }
    primary
}

/// 원 수식 face의 실제 프로그램이 이 글자를 갖는가. 글리프 런과 같은 후보 목록으로 판정한다.
pub(super) fn source_face_covers(fonts: &EquationFonts<'_>, family: &str, character: char) -> bool {
    select_typeface_for_character(&source_face_candidates(fonts, family), character).is_some()
}

pub(super) fn draw_hancom_glyphs(
    canvas: &Canvas,
    fonts: &EquationFonts<'_>,
    run: &GlyphRun,
    x: f64,
    baseline_y: f64,
    font_size: f64,
    color: Color,
) {
    let primary = source_face_candidates(fonts, run.font_family);
    let mut fallbacks = [None, None];
    let mut semantic_text = None;
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    for ((character, offset), shear) in run.glyphs.chars().zip(&run.positions).zip(&run.shears) {
        let (draw_character, selected, slanted) =
            if let Some(original) = select_typeface_for_character(&primary, character) {
                (character, Some(original.typeface.clone()), false)
            } else {
                let (semantic, intrinsic_italic) =
                    crate::renderer::equation::hancom_glyphs::semantic_fallback_glyph(
                        run.font_family,
                        character,
                    )
                    .unwrap_or((character, false));
                let text = semantic_text.get_or_insert_with(|| {
                    run.glyphs
                        .chars()
                        .map(|ch| {
                            crate::renderer::equation::hancom_glyphs::semantic_fallback_glyph(
                                run.font_family,
                                ch,
                            )
                            .map_or(ch, |(semantic, _)| semantic)
                        })
                        .collect::<String>()
                });
                let chain = fallbacks[usize::from(intrinsic_italic)].get_or_insert_with(|| {
                    equation_typeface_chain(fonts, text, intrinsic_italic, false, None)
                });
                let style = equation_font_style(text, intrinsic_italic, false);
                let (draw_character, face, slanted) = resolve_glyph(fonts, chain, semantic, style);
                (draw_character, face, slanted || intrinsic_italic)
            };
        let skew = synthetic_skew(slanted, selected.as_ref());
        let mut font = selected
            .map(|typeface| {
                Font::new(
                    super::super::pdf_fonts::for_output(fonts.pdf_fonts, fonts.font_mgr, typeface),
                    font_size as f32,
                )
            })
            .unwrap_or_default();
        font.set_size(font_size as f32);
        font.set_edging(font::Edging::AntiAlias);
        font.set_hinting(skia_safe::FontHinting::None);
        font.set_subpixel(true);
        font.set_skew_x(-(*shear as f32) + skew);
        // No measure_str or accumulated fallback advances: these are the
        // producer's original origins, baseline and per-character shear.
        let origin = ((x + offset) as f32, baseline_y as f32);
        // PDF에서도 그린 문자를 그대로 추출한다. 빼기 기호의 글자를 '-'로 바꿔 적으면 기준선이 다른 글자가
        // 뒤따를 때(분수·첨자) PDFium이 줄 끝 하이픈으로 보고 지운다.
        canvas.draw_str(draw_character.to_string(), origin, &font, &paint);
    }
}

pub(super) fn draw_stretch_bracket(
    canvas: &Canvas,
    fonts: &EquationFonts<'_>,
    bracket: &str,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    color: Color,
    fs: f64,
) {
    if matches!(bracket, "{" | "}") {
        let commands =
            crate::renderer::equation::brace_stretch::commands(x, y, w, h, fs, bracket == "}");
        super::super::equation_glyph::draw_outline(canvas, &commands, 0.0, 0.0, color, None);
        return;
    }
    let mid_x = x + w / 2.0;
    let paint = stroke_paint(color, fs * 0.04);

    match bracket {
        "(" => {
            let mut path = PathBuilder::new();
            path.move_to(((mid_x + w * 0.2) as f32, y as f32));
            path.quad_to(
                (x as f32, (y + h / 2.0) as f32),
                ((mid_x + w * 0.2) as f32, (y + h) as f32),
            );
            canvas.draw_path(&path.detach(), &paint);
        }
        ")" => {
            let mut path = PathBuilder::new();
            path.move_to(((mid_x - w * 0.2) as f32, y as f32));
            path.quad_to(
                ((x + w) as f32, (y + h / 2.0) as f32),
                ((mid_x - w * 0.2) as f32, (y + h) as f32),
            );
            canvas.draw_path(&path.detach(), &paint);
        }
        "[" => {
            let mut path = PathBuilder::new();
            path.move_to(((mid_x + w * 0.2) as f32, y as f32));
            path.line_to(((mid_x - w * 0.2) as f32, y as f32));
            path.line_to(((mid_x - w * 0.2) as f32, (y + h) as f32));
            path.line_to(((mid_x + w * 0.2) as f32, (y + h) as f32));
            canvas.draw_path(&path.detach(), &paint);
        }
        "]" => {
            let mut path = PathBuilder::new();
            path.move_to(((mid_x - w * 0.2) as f32, y as f32));
            path.line_to(((mid_x + w * 0.2) as f32, y as f32));
            path.line_to(((mid_x + w * 0.2) as f32, (y + h) as f32));
            path.line_to(((mid_x - w * 0.2) as f32, (y + h) as f32));
            canvas.draw_path(&path.detach(), &paint);
        }
        "|" => {
            canvas.draw_line(
                (mid_x as f32, y as f32),
                (mid_x as f32, (y + h) as f32),
                &paint,
            );
        }
        _ => {
            draw_text(
                canvas,
                fonts,
                bracket,
                mid_x,
                y + h * 0.7,
                h,
                false,
                false,
                color,
                true,
            );
        }
    }
}
