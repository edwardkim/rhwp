//! 구형 표시의 논리 전진과 선언 프레임에서 실제 글리프 원점을 함께 생산한다.
//!
//! 독립 영문·숫자 62자×1/2/3회 Print: 8d0992d1-ea91-4413-82ba-1f77d8e676ea.
//! 전진은 root 여백을 1로 정규화한 무차원 비율이다. 글리프 d1 폭이나 화면 px가 아니다.
//! 별도 너비·높이·크기·혼재 문자 44개 대조의 최대 x 오차는 96dpi에서 0.82987px다.
//! 명시적 그룹의 전진은 AST 소유를 읽어 계산하며, 글리프 크기와 세로 정렬은 보존한다.

use super::ast::EqNode;
use super::layout::{LayoutBox, LayoutKind};
use super::symbols::FontStyleKind;

#[path = "legacy_coordinate_plan.rs"]
mod plan;

pub(super) fn group_boundary_gap(left: &EqNode, right: &EqNode) -> Option<f64> {
    plan::group_boundary_gap(left, right)
}

// 독립 Print에서 얻은 root 여백 대비 논리 전진. 생성 근거와 교차 대조는
// task_semanticist21_20261024_legacy_equation_paint.md의 2931·2932·2959에 있다.
const UPPER: [f64; 26] = [
    3.92902788, 3.29155200, 3.29155200, 3.29155200, 3.29155200, 3.29155200, 3.29155200, 3.58579968,
    1.64839447, 1.64839447, 3.58579968, 3.29154957, 3.92902109, 3.29154957, 3.29154957, 3.03858903,
    3.29154957, 3.29154957, 2.78826602, 3.58579968, 3.58579968, 3.58579968, 3.58579968, 3.92902109,
    3.58579968, 2.78826602,
];
const LOWER: [f64; 26] = [
    2.49795890, 2.25592965, 2.25592965, 2.49795890, 2.25592965, 1.64839443, 2.49795890, 2.49795890,
    1.39494582, 1.39494582, 2.25592965, 1.39494582, 3.92902788, 2.78826414, 2.25592965, 2.25592965,
    2.25592965, 2.25592965, 1.64839443, 1.39494582, 2.78826414, 2.25592965, 3.29155200, 2.25592965,
    2.25592965, 2.25592965,
];
const DIGITS: [f64; 10] = [
    2.25593095, 2.25593095, 2.25593095, 2.25593095, 2.25593095, 2.25593095, 2.25593095, 2.25593095,
    2.25593095, 2.25593095,
];

fn cjk_letter(character: char) -> bool {
    character.is_alphabetic() && super::text_has_cjk(&character.to_string())
}

// 빈 버전 HYhwpEQ의 한컴 2020 Print에서 네 명령은 서로 다른 Type3
// 글꼴로 찍혀도 모두 1000/1000em이다. 논리 전진만 CHAR 평면에 반영한다.
fn command_advance(character: char) -> Option<f64> {
    matches!(character, '⋯' | '…' | '∩' | '∪').then_some(9.0 / 2.0)
}

fn advance(character: char) -> Option<f64> {
    match character {
        'A'..='Z' => Some(UPPER[character as usize - 'A' as usize]),
        'a'..='z' => Some(LOWER[character as usize - 'a' as usize]),
        '0'..='9' => Some(DIGITS[character as usize - '0' as usize]),
        // 독립 literal108조건과 CJK/연산자72조건의 root 단위 대비 전진이다.
        '%' | '△' | '․' | '=' | '+' | '-' => Some(9.0 / 2.0),
        '/' => Some(9.0 / 4.0),
        c if cjk_letter(c) => Some(9.0 / 2.0),
        _ => command_advance(character),
    }
}

/// 같은 glyph로 단순화돼도 명시적 Group·인용·함수는 별도의 계약이다.
fn linear_source(node: &EqNode) -> bool {
    match node {
        EqNode::Text(text) => !text.is_empty() && text.bytes().all(|ch| ch.is_ascii_alphabetic()),
        EqNode::Number(text) => !text.is_empty() && text.bytes().all(|ch| ch.is_ascii_digit()),
        EqNode::Row(items) => items.iter().all(linear_source),
        EqNode::FontStyle {
            style: FontStyleKind::Italic,
            body,
        } => linear_source(body),
        EqNode::Empty => true,
        _ => false,
    }
}

fn observe_line(font_size: f64, baseline: f64, frame: &mut Option<(f64, f64)>) -> Option<()> {
    if !font_size.is_finite() || font_size <= 0.0 || !baseline.is_finite() {
        return None;
    }
    let expected = frame.get_or_insert((font_size, baseline));
    ((font_size - expected.0).abs() <= 1e-8 && (baseline - expected.1).abs() <= 1e-8).then_some(())
}

fn inspect(
    value: &LayoutBox,
    parent_y: f64,
    frame: &mut Option<(f64, f64)>,
    count: &mut usize,
) -> Option<f64> {
    let y = parent_y + value.y;
    match &value.kind {
        LayoutKind::HancomGlyphs(run) => {
            let characters = run.glyphs.chars().count();
            if run.font_family != super::legacy_glyphs::FONT_FAMILY
                || run.positions.len() != characters
                || run.shears.len() != characters
            {
                return None;
            }
            let baseline = y + value.baseline + run.baseline_shift;
            observe_line(value.font_size, baseline, frame)?;
            let mut width = 0.0;
            for (character, shear) in run.glyphs.chars().zip(&run.shears) {
                // 이 표본의 영문은 기본 이탤릭이고 숫자는 정체다.
                let expected_shear = if character.is_ascii_alphabetic() {
                    0.333
                } else {
                    0.0
                };
                if (*shear - expected_shear).abs() > 1e-8 {
                    return None;
                }
                width += advance(character)?;
            }
            *count += characters;
            Some(width)
        }
        LayoutKind::MathSymbol(text) => {
            let mut chars = text.chars();
            let width = command_advance(chars.next()?)?;
            if chars.next().is_some() {
                return None;
            }
            observe_line(value.font_size, y + value.baseline, frame)?;
            *count += 1;
            Some(width)
        }
        LayoutKind::Text(text) if !text.is_empty() && text.chars().all(cjk_letter) => {
            observe_line(value.font_size, y + value.baseline, frame)?;
            *count += text.chars().count();
            text.chars()
                .try_fold(0.0, |width, ch| Some(width + advance(ch)?))
        }
        LayoutKind::Row(children) => children.iter().try_fold(0.0, |width, child| {
            Some(width + inspect(child, y, frame, count)?)
        }),
        LayoutKind::FontStyle {
            style: FontStyleKind::Italic,
            body,
        } => inspect(body, y, frame, count),
        LayoutKind::Empty => Some(0.0),
        _ => None,
    }
}

/// 자식의 논리 폭·원점도 같은 평면에 옮긴다. 세로 정렬·실제 font_size·shear는 유지한다.
fn place(value: &mut LayoutBox, scale: f64) -> f64 {
    let width = match &mut value.kind {
        LayoutKind::HancomGlyphs(run) => {
            let mut cursor = 0.0;
            for (character, position) in run.glyphs.chars().zip(&mut run.positions) {
                *position = cursor;
                cursor += advance(character).expect("검사한 논리 문자") * scale;
            }
            run.width = cursor;
            cursor
        }
        LayoutKind::Row(children) => {
            let mut cursor = 0.0;
            for child in children {
                child.x = cursor;
                cursor += place(child, scale);
            }
            cursor
        }
        LayoutKind::FontStyle { body, .. } => {
            body.x = 0.0;
            place(body, scale)
        }
        LayoutKind::Empty => 0.0,
        _ => unreachable!("검사한 선형 표시 트리"),
    };
    value.width = width;
    width
}

pub(super) fn project_linear(node: &EqNode, value: &mut LayoutBox, width: f64) -> bool {
    if !linear_source(node) || !width.is_finite() || width <= 0.0 {
        return false;
    }
    let mut count = 0;
    let Some(advance) = inspect(value, 0.0, &mut None, &mut count) else {
        return false;
    };
    if count == 0 || !advance.is_finite() || advance <= 0.0 {
        return false;
    }
    let scale = width / (1.0 + advance);
    let mut body = value.clone();
    place(&mut body, scale);
    body.x = scale;
    body.y = 0.0;
    value.width = width;
    value.kind = LayoutKind::Row(vec![body]);
    true
}

/// 모든 잉크가 같은 글줄에 있는 문자·그룹을 하나의 가로 좌표계에 둔다.
/// 자식의 원점과 폭도 그 좌표계를 사용한다. font_size·baseline·y는 바꾸지 않는다.
fn place_plan(
    value: &mut LayoutBox,
    positions: &mut impl Iterator<Item = (char, f64)>,
    scale: f64,
) {
    value.x = 0.0;
    value.width = match &mut value.kind {
        LayoutKind::HancomGlyphs(run) => {
            let mut end = 0.0;
            for (character, position) in run.glyphs.chars().zip(&mut run.positions) {
                let (expected, x) = positions.next().expect("대조한 문자 소유");
                debug_assert_eq!(character, expected);
                *position = (1.0 + x) * scale;
                end = *position + advance(character).expect("대조한 논리 전진") * scale;
            }
            run.width = end;
            end
        }
        LayoutKind::MathSymbol(text) => {
            let (character, x) = positions.next().expect("대조한 수학 기호");
            debug_assert_eq!(text.chars().next(), Some(character));
            value.x = (1.0 + x) * scale;
            command_advance(character).expect("대조한 기호 전진") * scale
        }
        LayoutKind::Text(text) => {
            let mut offsets = Vec::with_capacity(text.chars().count());
            let mut end = 0.0;
            for character in text.chars() {
                let (expected, x) = positions.next().expect("대조한 CJK 문자 소유");
                debug_assert_eq!(character, expected);
                let origin = (1.0 + x) * scale;
                offsets.push(origin);
                end = origin + advance(character).expect("대조한 CJK 전진") * scale;
            }
            let glyphs = text.clone();
            let shears = vec![0.0; offsets.len()];
            // 측정의 자연 Text는 그대로 두고, 수용한 같은 CHAR 평면에서만
            // 독립 Print의 face·원점·물리 baseline을 모든 painter에 발행한다.
            value.kind = LayoutKind::HancomGlyphs(super::hancom_glyphs::GlyphRun {
                font_family: "Haansoft Batang",
                glyphs,
                positions: offsets,
                shears,
                width: end,
                baseline_shift: value.font_size * 0.06,
            });
            end
        }
        LayoutKind::Row(children) => {
            let mut end: f64 = 0.0;
            for child in children {
                place_plan(child, positions, scale);
                end = end.max(child.x + child.width);
            }
            end
        }
        LayoutKind::FontStyle { body, .. } => {
            place_plan(body, positions, scale);
            body.x + body.width
        }
        LayoutKind::Empty => 0.0,
        _ => unreachable!("대조한 단일 글줄의 표시 트리"),
    };
}

fn displayed_characters(value: &LayoutBox, out: &mut Vec<char>) {
    match &value.kind {
        LayoutKind::HancomGlyphs(run) => out.extend(run.glyphs.chars()),
        LayoutKind::Text(text) | LayoutKind::MathSymbol(text) => out.extend(text.chars()),
        LayoutKind::Row(children) => {
            for child in children {
                displayed_characters(child, out);
            }
        }
        LayoutKind::FontStyle { body, .. } => displayed_characters(body, out),
        _ => {}
    }
}

pub(super) fn project(node: &EqNode, value: &mut LayoutBox, width: f64) -> bool {
    let Some(plan) = plan::Plan::source(node) else {
        return project_linear(node, value, width);
    };
    if !width.is_finite() || width <= 0.0 || !plan.width.is_finite() || plan.width <= 0.0 {
        return false;
    }
    let mut count = 0;
    if inspect(value, 0.0, &mut None, &mut count).is_none() || count == 0 {
        return false;
    }
    let mut actual = Vec::with_capacity(count);
    displayed_characters(value, &mut actual);
    if !actual
        .iter()
        .copied()
        .eq(plan.glyphs.iter().map(|(ch, _)| *ch))
    {
        return false;
    }
    let scale = width / (1.0 + plan.width);
    place_plan(value, &mut plan.glyphs.into_iter(), scale);
    value.width = width;
    true
}

/// 식의 처음에 온 `rm`·`it` 전환은 빈 항으로 남아 root 여백만큼 자리를 차지한다.
/// 한글 2022·2024 Print의 구명정 규정 45·217·219쪽 `rm …` 식 11개는 첫 글자가 이 폭만큼
/// 오른쪽에 있고, 같은 문서와 다른 문서의 전환 없는 식은 그렇지 않다.
pub(super) fn reserve_leading_font_switch(value: &mut LayoutBox) {
    // 여백 단위는 논리 전진 4.5단위가 1em인 좌표계의 한 단위다.
    let unit = value.font_size / (9.0 / 2.0);
    match &mut value.kind {
        LayoutKind::Row(children) => children.iter_mut().for_each(|child| child.x += unit),
        _ => {
            let mut body = value.clone();
            body.x = unit;
            body.y = 0.0;
            value.kind = LayoutKind::Row(vec![body]);
        }
    }
    value.width += unit;
}

/// 저장 폭이 이 수식 글꼴의 전진을 담지 못하는지 본다. 한글·숫자·연산자의 전진은 고정이므로,
/// 한 글줄의 그 합보다도 좁은 폭은 다른 한글 글꼴로 계산해 저장한 값이다.
/// 한글 2022·2024 Print도 그런 식은 저장 폭으로 좁히지 않고 자연 폭으로 놓는다
/// (`hwp3-sample16-hwp5*.hwp` 6쪽: 저장 폭은 자연 폭의 0.76~0.84배).
pub(super) fn exceeds_declared_width(value: &LayoutBox, width: f64) -> bool {
    /// 전진이 고정된 글자만 더한 하한과 한글 소유 여부.
    fn least(value: &LayoutBox) -> (f64, bool) {
        let text = |characters: &str| {
            characters.chars().fold((0.0, false), |(sum, cjk), c| {
                // 뺄셈표는 표시 트리에 U+2212로 들어 있다.
                let c = if c == '−' { '-' } else { c };
                let fixed = matches!(c, '0'..='9' | '%' | '=' | '+' | '-') || cjk_letter(c);
                let units = if fixed {
                    advance(c).unwrap_or(0.0)
                } else {
                    0.0
                };
                (
                    sum + units * value.font_size / (9.0 / 2.0),
                    cjk || cjk_letter(c),
                )
            })
        };
        let add = |a: (f64, bool), b: (f64, bool)| (a.0 + b.0, a.1 || b.1);
        let max = |a: (f64, bool), b: (f64, bool)| (a.0.max(b.0), a.1 || b.1);
        match &value.kind {
            LayoutKind::HancomGlyphs(run) => text(&run.glyphs),
            LayoutKind::Text(characters)
            | LayoutKind::Number(characters)
            | LayoutKind::Symbol(characters)
            | LayoutKind::MathSymbol(characters)
            | LayoutKind::FontGlyph {
                text: characters, ..
            } => text(characters),
            // `pile`의 행은 위아래로 쌓인 상자라 가장 긴 행만 폭을 요구한다.
            LayoutKind::Row(items)
                if items.len() > 1
                    && items
                        .windows(2)
                        .all(|pair| pair[1].y >= pair[0].y + pair[0].height) =>
            {
                items.iter().map(least).fold((0.0, false), max)
            }
            LayoutKind::Row(items) => items.iter().map(least).fold((0.0, false), add),
            LayoutKind::Fraction { numer, denom, .. } => max(least(numer), least(denom)),
            LayoutKind::Atop { top, bottom } => max(least(top), least(bottom)),
            LayoutKind::Subscript { base, sub: script }
            | LayoutKind::Superscript { base, sup: script } => add(least(base), least(script)),
            LayoutKind::SubSup { base, sub, sup } => add(least(base), max(least(sub), least(sup))),
            LayoutKind::Paren { body, .. }
            | LayoutKind::Color { body, .. }
            | LayoutKind::FontStyle { body, .. }
            | LayoutKind::Decoration { body, .. } => least(body),
            _ => (0.0, false),
        }
    }
    let (advance, cjk) = least(value);
    cjk && advance > width
}

/// 선택 문자열을 생략한 수식의 글줄과 첨자가 같은 선언 폭을 사용한다.
/// 여러 줄은 가장 긴 행의 전진폭을 공유한다.
/// 행마다 따로 맞추면 짧은 행의 들여쓰기와 아래첨자 원점이 어긋난다.
/// 글자 크기와 세로 메트릭은 유지하고 가로 원점과 전진만 선언 좌표계로 옮긴다.
pub(super) fn project_implicit_rows(value: &mut LayoutBox, width: f64) {
    fn project_box(value: &mut LayoutBox, scale: f64) {
        value.x *= scale;
        value.width *= scale;
        match &mut value.kind {
            LayoutKind::HancomGlyphs(run) => {
                for x in &mut run.positions {
                    *x *= scale;
                }
                run.width *= scale;
            }
            LayoutKind::Row(items) => {
                for item in items {
                    project_box(item, scale);
                }
            }
            LayoutKind::Subscript { base, sub: script }
            | LayoutKind::Superscript { base, sup: script } => {
                project_box(base, scale);
                project_box(script, scale);
            }
            // 분자·분모의 숫자 간격과 분수선도 같은 비율을 쓴다(한글 2020: 새터민 보고서
            // 83쪽 `{1} over {20} x`, 저장 폭 2150HU 의 분모 숫자 간격은 6.67px 가 아니라 5.5px).
            LayoutKind::Fraction {
                numer,
                denom,
                rule_start,
                rule_end,
                ..
            } => {
                project_box(numer, scale);
                project_box(denom, scale);
                *rule_start *= scale;
                *rule_end *= scale;
            }
            LayoutKind::SubSup { base, sub, sup } => {
                project_box(base, scale);
                project_box(sub, scale);
                project_box(sup, scale);
            }
            LayoutKind::Atop { top, bottom } => {
                project_box(top, scale);
                project_box(bottom, scale);
            }
            LayoutKind::BigOp {
                op_width,
                op_x,
                source_glyph,
                sub,
                sup,
                ..
            } => {
                *op_width *= scale;
                *op_x *= scale;
                for item in [source_glyph, sub, sup].into_iter().flatten() {
                    project_box(item, scale);
                }
            }
            LayoutKind::Paren {
                left_width,
                right_width,
                body,
                ..
            } => {
                *left_width *= scale;
                *right_width *= scale;
                project_box(body, scale);
            }
            LayoutKind::Color { body, .. }
            | LayoutKind::FontStyle { body, .. }
            | LayoutKind::Decoration { body, .. } => {
                project_box(body, scale);
            }
            _ => {}
        }
    }
    if value.width > 0.0 && width > 0.0 {
        project_box(value, width / value.width);
    }
}

/// 분수가 있는 생략 글꼴 수식의 세로 원점을 선언 높이의 평면으로 옮긴다.
///
/// 문서 #668의 147쪽 수식을 선언 높이 비율 0.787~1.574로 바꿔 한/글 2020에서 인쇄하면 글리프 크기는
/// 그대로이고, 본문 기준선은 자연 프레임의 자리에 남는다. 글자 기준선은 본문 기준선에서,
/// 분수선은 프레임의 위 끝에서 잰 거리만 같은 비율로 늘거나 준다. 늘인 괄호는 글리프 원점이 아니라 0.264em 아래의 논리 원점을 옮긴다.
pub(super) fn project_implicit_fraction_heights(value: &mut LayoutBox, height: f64) {
    struct Plane {
        scale: f64,
        baseline: f64,
    }
    impl Plane {
        fn text(&self, y: f64) -> f64 {
            self.baseline + self.scale * (y - self.baseline)
        }
        fn rule(&self, y: f64) -> f64 {
            self.scale * y
        }
    }
    fn owns_fraction(value: &LayoutBox) -> bool {
        match &value.kind {
            LayoutKind::Fraction { .. } => true,
            LayoutKind::Row(items) => items.iter().any(owns_fraction),
            LayoutKind::Color { body, .. } | LayoutKind::FontStyle { body, .. } => {
                owns_fraction(body)
            }
            _ => false,
        }
    }
    fn place(value: &mut LayoutBox, parent_y: f64, plane: &Plane) {
        let y = parent_y + value.y;
        match &mut value.kind {
            LayoutKind::Row(items) => {
                for item in items {
                    place(item, y, plane);
                }
            }
            LayoutKind::Fraction {
                numer,
                denom,
                axis_height,
                ..
            } => {
                let rule = y + value.baseline - *axis_height;
                *axis_height -= plane.rule(rule) - rule;
                place(numer, y, plane);
                place(denom, y, plane);
            }
            LayoutKind::Subscript { base, sub: script }
            | LayoutKind::Superscript { base, sup: script } => {
                // 첨자의 본문 상대 원점은 유지하고 본문 기준선만 옮긴다.
                let baseline = y + base.y + base.baseline;
                let shift = plane.text(baseline) - baseline;
                base.y += shift;
                script.y += shift;
            }
            LayoutKind::Color { body, .. } | LayoutKind::FontStyle { body, .. } => {
                place(body, y, plane);
            }
            LayoutKind::FontGlyph {
                paint: Some(paint), ..
            } if paint.scale_x != 1.0 => {
                let origin = y + value.baseline + value.font_size / 2.03 * 0.264;
                value.y += plane.text(origin) - origin;
            }
            _ => {
                let baseline = y + value.baseline;
                value.y += plane.text(baseline) - baseline;
            }
        }
    }
    if value.height > 0.0 && height > 0.0 && owns_fraction(value) {
        let plane = Plane {
            scale: height / value.height,
            baseline: value.baseline,
        };
        place(value, 0.0, &plane);
    }
}
