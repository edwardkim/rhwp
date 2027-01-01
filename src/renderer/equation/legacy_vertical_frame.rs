//! 원본 저장 상자를 가진 옛 수식의 세로 배치.
//!
//! 독립 한글 2020 11.0.0.9172 Print의 5·7·8·9·10pt 첨자·분수·합 수식 49개를 대조했다.
//! 본체 기준선은 자연 논리 프레임의 위 끝에서 재고, 첨자·분자·분모·한계값이 본체 기준선에서
//! 떨어진 거리는 선언 높이와 자연 높이의 비율을 따른다. 글자 크기는 바꾸지 않는다.
//! 가로 원점과 전진은 `legacy_coordinate_plane`이 소유하며 여기서 바꾸지 않는다.

use super::layout::{FontGlyphPaint, LayoutBox, LayoutKind, LEGACY_GREEK_FAMILY};
use super::symbols::DecoKind;

/// 옛 글줄의 논리 높이 1.2em과 84% 기준선.
const LINE: f64 = 1.2;
const LINE_ASCENT: f64 = LINE * 0.84;
/// 원본 글리프는 논리 기준선보다 0.04줄 위(글줄의 80%)에 그린다.
const GLYPH_RISE: f64 = LINE * (0.84 - 0.8);
/// 아래첨자의 기준선 하강. `script_geometry`의 독립 40조건과 같은 값이다.
const SUBSCRIPT_DROP: f64 = 0.28;
/// 첨자 글자 크기의 비율.
const SCRIPT: f64 = 0.64;
/// 두 글줄 분수의 논리 높이와 기준선 비율.
const FRACTION: f64 = 2.34;
const FRACTION_ASCENT: f64 = FRACTION * 0.67;
/// 합·곱 기호가 위·아래 한계값 글줄과 본체 기준선 사이에 예약하는 높이.
const LIMIT_ABOVE: f64 = 0.803;
const LIMIT_BELOW: f64 = 0.72;
const LIMIT_HEAD: f64 = 0.075;
const OPERATOR_DROP: f64 = 0.11;
/// 분수선이 분자 글줄의 아래 끝보다 올라간 거리와 선 굵기.
const RULE_RISE: f64 = 0.04;
const RULE: f64 = 0.03;
/// 위 모자 기호가 글줄 위에 더하는 높이.
const HAT: f64 = 0.15;
/// 한 글리프로 늘인 괄호의 크기는 본체 논리 높이를 따른다(2.34em 본체에서 2.03em).
const DELIMITER_SIZE: f64 = 2.03 / FRACTION;
/// 이보다 높은 본체의 괄호는 조각 글리프로 이어 그린다.
const DELIMITER_LIMIT: f64 = 3.2;
/// 이어 그린 괄호의 잉크가 본체 논리 높이에서 차지하는 비율.
const DELIMITER_INK: f64 = 0.84;

/// 기준선 위·아래의 자연 논리 점유.
#[derive(Clone, Copy)]
struct Frame {
    ascent: f64,
    descent: f64,
}

impl Frame {
    fn line(fs: f64) -> Self {
        Self {
            ascent: fs * LINE_ASCENT,
            descent: fs * (LINE - LINE_ASCENT),
        }
    }

    fn height(self) -> f64 {
        self.ascent + self.descent
    }

    fn union(self, other: Self) -> Self {
        Self {
            ascent: self.ascent.max(other.ascent),
            descent: self.descent.max(other.descent),
        }
    }

    fn lowered(self, distance: f64) -> Self {
        Self {
            ascent: self.ascent - distance,
            descent: self.descent + distance,
        }
    }

    fn fits_line(self, fs: f64) -> bool {
        self.height() <= fs * LINE + 1e-6
    }

    /// 모자 기호는 본체 위만 늘리므로 첨자의 하강을 바꾸지 않는다. 한 단계 아래첨자까지는
    /// 이어 붙은 다음 첨자도 같은 기준선에 놓인다(`C_H`_max`).
    fn keeps_script_descent(self, fs: f64) -> bool {
        self.descent <= Self::line(fs * SCRIPT).lowered(fs * SUBSCRIPT_DROP).descent + 1e-6
    }
}

/// 여러 글줄을 이미 자기 좌표로 조립한 행. 그 내부는 다시 나누지 않는다.
fn assembled(value: &LayoutBox, items: &[LayoutBox]) -> bool {
    items
        .iter()
        .any(|item| (item.y + item.baseline - value.baseline).abs() > 1e-6)
}

fn blank(value: &LayoutBox) -> bool {
    match &value.kind {
        LayoutKind::Empty | LayoutKind::Space(_) => true,
        LayoutKind::Row(items) => items.iter().all(blank),
        LayoutKind::Color { body, .. } | LayoutKind::FontStyle { body, .. } => blank(body),
        _ => false,
    }
}

/// 첨자·한계값·모자 기호·그리스 문자가 있는 식만 이 배치가 필요하다.
fn applies(value: &LayoutBox) -> bool {
    match &value.kind {
        LayoutKind::Subscript { .. }
        | LayoutKind::SubSup { .. }
        | LayoutKind::BigOp { .. }
        | LayoutKind::Decoration { .. } => true,
        LayoutKind::FontGlyph { font_family, .. } => *font_family == LEGACY_GREEK_FAMILY,
        LayoutKind::Row(items) => items.iter().any(applies),
        LayoutKind::Fraction { numer, denom, .. } => applies(numer) || applies(denom),
        LayoutKind::Paren { body, .. }
        | LayoutKind::Color { body, .. }
        | LayoutKind::FontStyle { body, .. } => applies(body),
        _ => false,
    }
}

fn limit(value: &LayoutBox) -> bool {
    matches!(&value.kind, LayoutKind::BigOp { symbol, .. } if matches!(symbol.as_str(), "∑" | "∏"))
}

/// 인쇄본으로 확인한 구조의 자연 프레임만 돌려준다. 그 밖의 구조는 기존 배치를 유지한다.
fn frame(value: &LayoutBox) -> Option<Frame> {
    let fs = value.font_size;
    match &value.kind {
        LayoutKind::HancomGlyphs(_)
        | LayoutKind::Text(_)
        | LayoutKind::Number(_)
        | LayoutKind::Symbol(_)
        | LayoutKind::MathSymbol(_)
        | LayoutKind::Function(_)
        | LayoutKind::FontGlyph { .. }
        | LayoutKind::Space(_)
        | LayoutKind::Empty => Some(Frame::line(fs)),
        LayoutKind::Row(items) if assembled(value, items) => Some(Frame::line(fs).union(Frame {
            ascent: value.baseline,
            descent: value.height - value.baseline,
        })),
        LayoutKind::Row(items) => items
            .iter()
            .try_fold(Frame::line(fs), |all, item| Some(all.union(frame(item)?))),
        LayoutKind::Color { body, .. } | LayoutKind::FontStyle { body, .. } => frame(body),
        LayoutKind::Paren { body, .. } => frame(body),
        LayoutKind::Subscript { base, sub } => script(base, sub, fs),
        LayoutKind::SubSup { base, sub, sup } if blank(sup) => script(base, sub, fs),
        LayoutKind::Superscript { base, sup } if blank(sup) => frame(base),
        LayoutKind::Fraction { numer, denom, .. } => {
            let above = (frame(numer)?.height() - fs * LINE).max(0.0);
            let below = (frame(denom)?.height() - fs * LINE).max(0.0);
            let height = fs * FRACTION + above + below;
            // 옛 편집기는 기준선을 전체 높이의 정수 백분율로 내려 적는다.
            let percent = ((fs * FRACTION_ASCENT + above) / height * 100.0 + 1e-6).floor();
            let ascent = height * percent / 100.0;
            Some(Frame {
                ascent,
                descent: height - ascent,
            })
        }
        LayoutKind::BigOp { sub, sup, .. } if limit(value) => {
            let mut all = Frame::line(fs);
            if let Some(sup) = sup {
                let line = frame(sup)?;
                all = all.union(line.lowered(-(fs * LIMIT_ABOVE + line.descent)));
                all.ascent += fs * LIMIT_HEAD;
            }
            if let Some(sub) = sub {
                all = all.union(frame(sub)?.lowered(fs * LIMIT_BELOW));
            }
            Some(all)
        }
        LayoutKind::Decoration {
            kind: DecoKind::Hat,
            body,
            ..
        } => {
            let mut all = frame(body)?;
            all.ascent += fs * HAT;
            Some(all)
        }
        _ => None,
    }
}

fn script(base: &LayoutBox, sub: &LayoutBox, fs: f64) -> Option<Frame> {
    let base = frame(base)?;
    // 분수처럼 키 큰 본체 뒤의 첨자 하강은 이 인쇄본에 없어 추정하지 않는다.
    base.keeps_script_descent(fs)
        .then_some(base.union(frame(sub)?.lowered(fs * SUBSCRIPT_DROP)))
}

/// 자식 기준선을 부모 기준선에서 `distance`만큼 내린다.
fn attach(child: &mut LayoutBox, baseline: f64, distance: f64) {
    child.y = baseline + distance - child.baseline;
}

/// 한글 2020 Print의 모자 기호는 본체 폭에 맞춰 늘인 Batang `ˆ` 한 글자다.
/// 첨자 있는 본체에서는 글자도 함께 커지고, 커진 만큼 기준선이 내려간다.
fn hat(body: &LayoutBox, baseline: f64, fs: f64) -> LayoutBox {
    const ADVANCE: f64 = 0.3754;
    let tail = if scripted(body) { 0.3 } else { 0.12 };
    let x = body.x - fs * 0.04;
    let width = body.width + fs * (0.04 + tail);
    let size = (width * 1.07).max(fs);
    LayoutBox {
        font_size: size,
        x,
        y: baseline - fs * 0.08 + (size - fs) * 0.535,
        width,
        height: 0.0,
        baseline: 0.0,
        kind: LayoutKind::FontGlyph {
            text: "\u{2C6}".to_owned(),
            font_family: LEGACY_GREEK_FAMILY,
            outline: None,
            paint: Some(FontGlyphPaint {
                scale_x: width / (size * ADVANCE),
                stroke_width: 0.0,
            }),
        },
    }
}

fn scripted(value: &LayoutBox) -> bool {
    match &value.kind {
        LayoutKind::Subscript { .. } | LayoutKind::SubSup { .. } => true,
        LayoutKind::Row(items) => items.iter().any(scripted),
        LayoutKind::Color { body, .. } | LayoutKind::FontStyle { body, .. } => scripted(body),
        _ => false,
    }
}

struct Placement {
    /// 선언 높이 / 자연 높이.
    scale: f64,
    /// 식 전체의 자연 상단부터 본체 논리 기준선까지의 거리.
    ascent: f64,
    /// 본체 글리프가 논리 기준선보다 올라간 거리.
    rise: f64,
}

impl Placement {
    /// 본체 기준선 위 `above`(자연 거리)에 놓인 경계의 표시 거리.
    /// 분수선은 글리프와 달리 선언 상자의 위 끝부터 같은 비율로 놓인다.
    fn edge(&self, above: f64, scale: f64) -> f64 {
        self.ascent - self.rise - (self.ascent - above) * scale
    }

    fn apply(&self, value: &mut LayoutBox) -> Option<()> {
        let fs = value.font_size;
        let own = frame(value)?;
        let scale = self.scale;
        let baseline = own.ascent * scale;
        let fixed = matches!(&value.kind, LayoutKind::Row(items) if assembled(value, items));
        match &mut value.kind {
            LayoutKind::Row(items) => {
                if items.is_empty() || fixed {
                    return Some(());
                }
                for item in items {
                    self.apply(item)?;
                    attach(item, baseline, 0.0);
                }
            }
            LayoutKind::Color { body, .. } | LayoutKind::FontStyle { body, .. } => {
                self.apply(body)?;
                attach(body, baseline, 0.0);
            }
            LayoutKind::Subscript { base, sub } => {
                self.apply(base)?;
                self.apply(sub)?;
                attach(base, baseline, 0.0);
                attach(sub, baseline, fs * SUBSCRIPT_DROP * scale);
            }
            LayoutKind::SubSup { base, sub, sup } => {
                self.apply(base)?;
                self.apply(sub)?;
                attach(base, baseline, 0.0);
                attach(sub, baseline, fs * SUBSCRIPT_DROP * scale);
                attach(sup, baseline, 0.0);
            }
            LayoutKind::Superscript { base, sup } => {
                self.apply(base)?;
                attach(base, baseline, 0.0);
                attach(sup, baseline, 0.0);
            }
            LayoutKind::Fraction {
                numer,
                denom,
                axis_height,
                rule_thickness,
                ..
            } => {
                let (top, bottom) = (frame(numer)?, frame(denom)?);
                self.apply(numer)?;
                self.apply(denom)?;
                attach(numer, baseline, (top.ascent - own.ascent) * scale);
                attach(denom, baseline, (own.descent - bottom.descent) * scale);
                *axis_height = self.edge(own.ascent - top.height(), scale) + fs * RULE_RISE;
                *rule_thickness = fs * RULE;
            }
            LayoutKind::BigOp {
                op_baseline,
                sub,
                sup,
                ..
            } => {
                *op_baseline = baseline + fs * OPERATOR_DROP;
                if let Some(sup) = sup {
                    let line = frame(sup)?;
                    self.apply(sup)?;
                    attach(sup, baseline, -(fs * LIMIT_ABOVE + line.descent) * scale);
                }
                if let Some(sub) = sub {
                    self.apply(sub)?;
                    attach(sub, baseline, fs * LIMIT_BELOW * scale);
                }
            }
            LayoutKind::Decoration { body, .. } => {
                self.apply(body)?;
                attach(body, baseline, 0.0);
                let hat = hat(body, baseline, fs);
                let body = (**body).clone();
                value.kind = LayoutKind::Row(vec![body, hat]);
            }
            LayoutKind::FontGlyph { font_family, .. } if *font_family == LEGACY_GREEK_FAMILY => {
                // 대체 face의 그리스 문자는 원본 글리프와 달리 논리 기준선에 놓인다.
                let mut glyph = value.clone();
                glyph.x = 0.0;
                glyph.y = fs * GLYPH_RISE;
                value.kind = LayoutKind::Row(vec![glyph]);
                return Some(());
            }
            LayoutKind::Paren { .. } => return self.delimiters(value, own),
            _ => return Some(()),
        }
        value.baseline = baseline;
        value.height = own.height() * scale;
        // 글자 크기는 줄이지 않으므로 낮은 선언 높이에서도 첨자 글줄 전체를 담는다.
        if let LayoutKind::Subscript { base, sub } | LayoutKind::SubSup { base, sub, .. } =
            &value.kind
        {
            for child in [base, sub] {
                value.height = value.height.max(child.y + child.height);
            }
        }
        Some(())
    }

    /// 늘인 괄호는 선언 높이로 다시 늘이지 않고 자연 높이로 그린다. 그 중심만 식의 비율을 따른다.
    fn delimiters(&self, value: &mut LayoutBox, own: Frame) -> Option<()> {
        let fs = value.font_size;
        let width = value.width;
        let LayoutKind::Paren {
            left,
            right,
            left_width,
            right_width,
            delimiter_height,
            glyph_delimiters,
            body,
            ..
        } = &mut value.kind
        else {
            return None;
        };
        self.apply(body)?;
        if own.fits_line(fs) {
            value.baseline = body.baseline;
            value.height = body.height;
            body.y = 0.0;
            return Some(());
        }
        let center = self.edge((own.ascent - own.descent) / 2.0, (1.0 + self.scale) / 2.0);
        if own.height() > fs * DELIMITER_LIMIT || left != "(" || right != ")" {
            *delimiter_height = own.height() * DELIMITER_INK;
            *glyph_delimiters = false;
            value.baseline = center + *delimiter_height / 2.0;
            value.height = *delimiter_height;
            attach(body, value.baseline, 0.0);
            return Some(());
        }
        let size = own.height() * DELIMITER_SIZE;
        let baseline = body.baseline;
        let glyph = |text: &str, x: f64, slot: f64| LayoutBox {
            font_size: size,
            x,
            y: baseline - center + size * super::layout::AXIS_HEIGHT,
            width: slot,
            height: 0.0,
            baseline: 0.0,
            kind: LayoutKind::FontGlyph {
                text: text.to_owned(),
                font_family: super::legacy_glyphs::FONT_FAMILY,
                outline: None,
                paint: Some(FontGlyphPaint {
                    scale_x: 0.49,
                    stroke_width: 0.0,
                }),
            },
        };
        let opening = glyph(left, 0.0, *left_width);
        let closing = glyph(right, width - *right_width, *right_width);
        let mut inner = (**body).clone();
        inner.y = 0.0;
        value.baseline = baseline;
        value.height = inner.height;
        value.kind = LayoutKind::Row(vec![opening, inner, closing]);
        Some(())
    }
}

/// 선언 높이에 맞춘 세로 배치를 만든다. 확인하지 않은 구조이면 값을 바꾸지 않고 `false`를 돌려준다.
pub(super) fn place(value: &mut LayoutBox, declared_height: f64) -> bool {
    let fs = value.font_size;
    if !applies(value) {
        return false;
    }
    let Some(own) = frame(value) else {
        return false;
    };
    let scale = declared_height / own.height();
    if !scale.is_finite() || !(0.6..=1.6).contains(&scale) {
        return false;
    }
    let mut placed = value.clone();
    let placement = Placement {
        scale,
        ascent: own.ascent,
        rise: fs * GLYPH_RISE,
    };
    if placement.apply(&mut placed).is_none() {
        return false;
    }
    placed.y = own.ascent - fs * GLYPH_RISE - placed.baseline;
    *value = placed;
    true
}
