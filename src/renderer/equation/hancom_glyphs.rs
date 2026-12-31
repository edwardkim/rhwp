//! 한컴 수식의 실제 face·글리프·논리 전진을 모든 출력 경로에 함께 전달한다.
//! HYhwpEQ의 cmap/hmtx는 설치 HYHWPEQ.TTF(UPM 1024)에서 확인했다.
//! HancomEQN은 별도 GDI 메트릭을 사용한다. 두 글꼴을 서로 치환하지 않는다.

pub const FONT_FAMILY: &str = "HyhwpEQ";

#[derive(Debug, Clone, serde::Serialize)]
pub struct GlyphRun {
    pub font_family: &'static str,
    pub glyphs: String,
    pub positions: Vec<f64>,
    pub shears: Vec<f64>,
    pub width: f64,
    pub baseline_shift: f64,
}

#[derive(Clone, Copy)]
pub(super) enum Role {
    Variable {
        italic: bool,
    },
    Number,
    DecimalPoint,
    Operator,
    Greek,
    BigOperator,
    SmallOperator,
    LegacyLiteral,
    /// 현대 HYhwpEQ의 인용 문자. 인용 밖 미분 prime과 구분한다.
    QuotedLiteral,
}

pub(super) fn is_operator(text: &str) -> bool {
    matches!(
        text,
        "+" | "-" | "=" | ":" | "<" | ">" | "×" | "÷" | "∗" | "≤" | "≥" | "∘"
    )
}

const ITALIC_LOWER: [u16; 26] = [
    541, 439, 442, 532, 476, 553, 487, 590, 352, 421, 532, 305, 899, 614, 496, 515, 457, 462, 480,
    369, 585, 496, 732, 585, 502, 476,
];
const ITALIC_UPPER: [u16; 26] = [
    768, 725, 739, 782, 696, 667, 803, 768, 369, 526, 795, 640, 938, 768, 795, 696, 795, 753, 568,
    739, 768, 768, 1051, 768, 768, 625,
];
const ROMAN_LOWER: [u16; 26] = [
    512, 554, 512, 554, 554, 384, 554, 554, 298, 298, 554, 298, 853, 554, 554, 554, 554, 426, 512,
    384, 554, 554, 810, 597, 597, 469,
];
const ROMAN_UPPER: [u16; 26] = [
    768, 682, 682, 725, 682, 640, 725, 768, 384, 469, 768, 640, 938, 768, 725, 640, 725, 682, 640,
    768, 768, 725, 981, 682, 682, 640,
];
const NUMBERS: [u16; 10] = [512, 512, 512, 512, 512, 512, 512, 512, 512, 512];

fn glyph(ch: char, role: Role) -> Option<(char, u16)> {
    let (code, advance) = match role {
        Role::Variable { italic } if ch.is_ascii_lowercase() => {
            let index = ch as usize - 'a' as usize;
            if italic {
                (0xe0e5 + index as u32, ITALIC_LOWER[index])
            } else {
                (ch as u32, ROMAN_LOWER[index])
            }
        }
        Role::Variable { italic } if ch.is_ascii_uppercase() => {
            let index = ch as usize - 'A' as usize;
            if italic {
                (0xe000 + index as u32, ITALIC_UPPER[index])
            } else {
                (ch as u32, ROMAN_UPPER[index])
            }
        }
        Role::Number if ch.is_ascii_digit() => {
            let index = ch as usize - '0' as usize;
            let code = if index == 0 {
                0xe03d
            } else {
                0xe033 + index as u32
            };
            (code, NUMBERS[index])
        }
        // 한컴은 소수점의 글리프와 자연 전진을 숫자 글리프와 따로 소비한다.
        Role::DecimalPoint if ch == '.' => (0xe053, 283),
        Role::Operator => match ch {
            '+' => (0xe048, 795),
            '-' => (0xe046, 774),
            '=' => (0xe047, 795),
            ':' => (0xe04f, 283),
            '<' => (0xe055, 864),
            '>' => (0xe056, 864),
            '×' => (0xd7, 831),
            '÷' => (0xf7, 831),
            '∗' => (0x2217, 1024),
            '≤' => (0x2264, 1024),
            '≥' => (0x2265, 1024),
            // 독립 두 face·네 크기 Print의 논리 기호는 각 원본 face의 1em이다.
            // 이항 연산자로 분류하거나 명시적 ~의 여백을 여기서 더하지 않는다.
            '∴' => (0x2234, 1024),
            '∵' => (0x2235, 1024),
            ',' => (0xe052, 283),
            // 독립 Print의 일반 괄호는 ASCII glyph가 아닌 수학 PUA다.
            '(' => (0xe044, 398),
            ')' => (0xe045, 398),
            // 독립 현대 Print에서 인라인 |와 vert는 수학용 U+E04D를 쓴다.
            '|' => (0xe04d, 205),
            _ => return None,
        },
        Role::Greek => {
            if let Some(index) = "αβγδεζηθικλμνξοπρστυφχψω".chars().position(|c| c == ch)
            {
                (0xe09d + index as u32, 0)
            } else {
                let index = "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩ".chars().position(|c| c == ch)?;
                (0xe085 + index as u32, 0)
            }
        }
        Role::BigOperator if ch == '∑' => (0xe067, 739),
        // 한글 2022 4645 Print의 큰 곱은 이 PUA를 본문의 1.8배로 그린다. 두 수식 face의
        // hmtx는 768/1024이고 세로 범위는 합 U+E067과 같은 2..702다.
        Role::BigOperator if ch == '∏' => (0xe068, 768),
        // 독립 정상 저장본의 SMALLPROD는 두 수식 face의 Unicode U+220F다.
        // 큰 연산자용 PUA와 구분하며 본문 크기의 한 em 전진을 소비한다.
        Role::SmallOperator if ch == '∏' => (0x220f, 1024),
        // 독립 6/7/9/10/12/18pt Print의 인용 작은따옴표는 ASCII/prime이
        // 아닌 이 PUA다. 설치 공통 HYhwpEQ의 hmtx도 163/1024다.
        Role::QuotedLiteral if ch == '\'' => (0xe050, 163),
        // A legacy equation's literal triangle and one-dot leader occupy
        // full symbol slots in Hancom Print. The equation font has no U+2024
        // cmap entry; its mathematical dot is U+22C5, with that same advance.
        // Keep this projection in the shared glyph result, not in a painter.
        Role::LegacyLiteral => match ch {
            '△' => (0x25b3, 1024),
            '․' => (0x22c5, 1024),
            // The legacy equation percent is the mathematical PUA glyph,
            // not ASCII percent or a generic italic text fallback. Its HFT
            // logical slot is one em, distinct from the TTF hmtx853/1024.
            '%' => (0xe042, 1024),
            _ => return None,
        },
        _ => return None,
    };
    Some((char::from_u32(code)?, advance))
}

/// Decode this producer's private font codes only when the original face is
/// unavailable. Reuse `glyph` so painter fallbacks cannot invent another code
/// table. Uppercase italic runs already carry their shear; lowercase PUA glyphs
/// contain intrinsic italic outlines and need an italic fallback face instead.
pub(crate) fn semantic_fallback_glyph(family: &str, encoded: char) -> Option<(char, bool)> {
    use std::collections::BTreeMap;
    use std::sync::OnceLock;
    type Mappings = BTreeMap<char, (char, bool)>;
    static MAPPINGS: OnceLock<(Mappings, Mappings)> = OnceLock::new();
    // 구형 수식 face는 1em 슬롯의 뺄셈표를 '-' 코드에 둔다. 공개 글꼴의 같은 코드는
    // 짧은 붙임표라, 원 face가 없을 때는 뜻이 같은 U+2212로 그린다.
    if encoded == '-' && family.eq_ignore_ascii_case(super::legacy_glyphs::FONT_FAMILY) {
        return Some(('−', false));
    }
    if !(0xe000..=0xf8ff).contains(&(encoded as u32)) {
        return None;
    }
    let hancom_eqn = family.eq_ignore_ascii_case("HancomEQN");
    if !hancom_eqn && !family.eq_ignore_ascii_case(FONT_FAMILY) {
        return None;
    }
    if family.eq_ignore_ascii_case(FONT_FAMILY) && encoded == '\u{e05b}' {
        return Some(('∫', false));
    }
    let maps = MAPPINGS.get_or_init(|| {
        let build = |extended: bool| {
            let mut map = Mappings::new();
            let characters = ('A'..='Z').chain('a'..='z').chain('0'..='9').chain(
                "+-= :<>×÷≤≥∴∵,.()|'αβγδεζηθικλμνξοπρστυφχψωΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩ∑∏△․%".chars(),
            );
            for character in characters {
                for role in [
                    Role::Variable { italic: false },
                    Role::Variable { italic: true },
                    Role::Number,
                    Role::DecimalPoint,
                    Role::Operator,
                    Role::Greek,
                    Role::BigOperator,
                    Role::SmallOperator,
                    Role::QuotedLiteral,
                    Role::LegacyLiteral,
                ] {
                    if !extended && matches!(role, Role::Greek | Role::BigOperator) {
                        continue;
                    }
                    if let Some((code, _)) = glyph(character, role) {
                        if (0xe000..=0xf8ff).contains(&(code as u32)) {
                            let intrinsic_italic = matches!(role, Role::Variable { italic: true })
                                && character.is_ascii_lowercase();
                            // 수식의 빼기 기호는 문장용 하이픈보다 길다. 원 face의 글리프 대신 그릴 때도 같다.
                            let display = if character == '-' { '−' } else { character };
                            map.insert(code, (display, intrinsic_italic));
                        }
                    }
                }
            }
            map
        };
        (build(false), build(true))
    });
    (if hancom_eqn { &maps.1 } else { &maps.0 })
        .get(&encoded)
        .copied()
}

/// 원 face의 실제 공급 범위를 아는 표면이 그 face에 없는 PUA 대신 그릴 공개 문자.
/// 원 face가 글리프를 가졌거나 의미 대응이 없으면 `None`이고 원 코드를 그대로 그린다.
/// 실제 수식 face에 원본 연산자 코드가 있을 때만 원본 표시 상자를 선택한다.
pub(crate) fn available_operator_glyph<'a>(
    glyph: Option<&'a super::layout::LayoutBox>,
    source_covers: Option<&dyn Fn(&str, char) -> bool>,
) -> Option<&'a super::layout::LayoutBox> {
    let glyph = glyph?;
    let super::layout::LayoutKind::HancomGlyphs(run) = &glyph.kind else {
        return None;
    };
    run.glyphs
        .chars()
        .all(|ch| source_covers.is_none_or(|covers| covers(run.font_family, ch)))
        .then_some(glyph)
}

/// SVG·Canvas가 같은 판정을 쓴다.
pub(crate) fn source_fallback_glyph(
    family: &str,
    encoded: char,
    source_covers: &dyn Fn(&str, char) -> bool,
) -> Option<(char, bool)> {
    semantic_fallback_glyph(family, encoded).filter(|_| !source_covers(family, encoded))
}

const HANCOM_EQN_FAMILY: &str = "HancomEQN";
/// 구형 수식의 원 face. 빼기 기호를 공개 코드 '-'에 둔다.
pub(crate) const LEGACY_FAMILY: &str = super::legacy_glyphs::FONT_FAMILY;

/// 없을 때 공개 글꼴로 대체하는 원 수식 face의 이름. 다른 이름이면 `None`이다.
pub(crate) fn source_family(name: &str) -> Option<&'static str> {
    [FONT_FAMILY, HANCOM_EQN_FAMILY, LEGACY_FAMILY]
        .into_iter()
        .find(|family| family.eq_ignore_ascii_case(name))
}

/// 기울임이 윤곽 자체에 있는 단일 변수의 런과 원 코드, 공개 문자.
pub(super) fn intrinsic_variable(
    body: &super::layout::LayoutBox,
) -> Option<(&GlyphRun, char, char)> {
    let super::layout::LayoutKind::HancomGlyphs(run) = &body.kind else {
        return None;
    };
    if run.font_family != FONT_FAMILY
        || run.positions.as_slice() != [0.0]
        || run.shears.as_slice() != [0.0]
    {
        return None;
    }
    let mut codes = run.glyphs.chars();
    let code = codes.next()?;
    let (ch, true) = semantic_fallback_glyph(run.font_family, code)? else {
        return None;
    };
    codes.next().is_none().then_some((run, code, ch))
}

/// 윗장식 밑의 단일 이탤릭 변수는 일반 글꼴의 기울임체와 잉크 모양이 다르다.
/// 원 face가 없을 때만 공개 수학 윤곽을 쓰고, 런의 원점과 전진은 그대로 둔다.
#[cfg(any(feature = "native-skia", target_arch = "wasm32"))]
pub(crate) fn accented_variable_outline(
    kind: super::symbols::DecoKind,
    body: &super::layout::LayoutBox,
    bold: bool,
    source_covers: &dyn Fn(&str, char) -> bool,
) -> Option<Vec<super::GlyphOutlineCommand>> {
    use super::symbols::DecoKind::{Acute, Arch, Check, Grave};
    if bold || !matches!(kind, Acute | Arch | Check | Grave) {
        return None;
    }
    let (run, code, ch) = intrinsic_variable(body)?;
    if source_covers(run.font_family, code) {
        return None;
    }
    super::variable_outline::commands_at_origin(
        ch,
        body.font_size,
        body.baseline + run.baseline_shift,
        true,
    )
}

// 관계형. 합성 글리프 공급 여부, 굵기와 장식 종류에 따른 윤곽 선택을 검사한다.
// 2026-12-16T11:21:13+09:00. 직전 e4980b42eef3 (2026-12-16T11:13:46+09:00).
#[cfg(all(test, feature = "native-skia"))]
#[test]
fn accented_outline_requires_missing_intrinsic_glyph() {
    use super::layout::{EqLayout, LayoutKind};
    use super::symbols::DecoKind;
    let equation = crate::model::control::Equation {
        font_size: 9600,
        font_name: FONT_FAMILY.into(),
        version_info: "Equation Version 60".into(),
        ..Default::default()
    };
    let layout = EqLayout::for_equation(&equation, 96.0);
    let marked = layout.layout(&super::parser::parse("check x"));
    let LayoutKind::Decoration { kind, body, .. } = &marked.kind else {
        panic!("expected check decoration")
    };
    let missing = |_: &str, _: char| false;
    let present = |family: &str, ch: char| family == FONT_FAMILY && ch == '\u{e0fc}';
    assert!(accented_variable_outline(*kind, body, false, &missing).is_some());
    assert!(accented_variable_outline(*kind, body, false, &present).is_none());
    assert!(accented_variable_outline(*kind, body, true, &missing).is_none());
    assert!(accented_variable_outline(DecoKind::Bar, body, false, &missing).is_none());
}

/// 낱 글리프 상자(`LayoutKind::FontGlyph`)의 원 face 글자를 대신 그릴 문자.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SourceGlyphFallback {
    /// 원 수식 face의 이름. 같은 글자를 글리프 런으로 그릴 때의 `GlyphRun::font_family`와 같다.
    pub(crate) family: &'static str,
    pub(crate) semantic: char,
    /// 소문자 PUA의 내재 기울임. 대체 글꼴은 기울임체로 그린다.
    pub(crate) intrinsic_italic: bool,
}

/// 낱 글리프 상자가 원 face 글자 대신 그릴 것.
#[derive(Clone, Debug)]
pub(crate) enum FontGlyphFallback {
    /// 글리프 런과 같은 의미 문자(`%` 등).
    Semantic(SourceGlyphFallback),
    /// 구형 빼기 기호 또는 관계 화살표 조각의 공통 윤곽. 좌표는 상자 기준이고 가로 배율을 적용하기 전이다.
    Outline(Vec<super::GlyphOutlineCommand>),
}

/// 원 수식 face의 낱글자가 없을 때 구형 빼기 기호와 관계 화살표 조각은 윤곽으로,
/// 나머지는 글리프 런과 같은 의미 문자로 대체한다. SVG·Canvas·Native가 같은 판정을 쓴다.
pub(crate) fn font_glyph_source_fallback(
    font_family: &str,
    text: &str,
    font_size: f64,
    baseline: f64,
    source_covers: &dyn Fn(&str, char) -> bool,
) -> Option<FontGlyphFallback> {
    let mut names = font_family
        .split(',')
        .map(|name| name.trim().trim_matches(['\'', '"']));
    let family = source_family(names.next()?)?;
    let mut glyphs = text.chars();
    let (Some(glyph), None) = (glyphs.next(), glyphs.next()) else {
        return None;
    };
    // 대체할 것이 있는 글자만 원 face 포함 여부를 묻는다. Native는 이 조회마다 원 face 후보를 만든다.
    // 구형 빼기도 공개 문자다. 낱글자 상자에 명시된 다음 글꼴이 해당 글자를
    // 공급하면 그 글꼴에 맡기고, 전부 없을 때만 인쇄본의 획을 그린다.
    let mut supplied = || {
        let public = !(0xe000..=0xf8ff).contains(&u32::from(glyph));
        source_covers(family, glyph)
            || public && names.any(|name| name != "serif" && source_covers(name, glyph))
    };
    if family == LEGACY_FAMILY && glyph == '-' {
        return (!supplied()).then(|| {
            FontGlyphFallback::Outline(super::legacy_symbol_ink::minus(font_size, baseline))
        });
    }
    if let Some((semantic, intrinsic_italic)) = semantic_fallback_glyph(family, glyph) {
        return (!supplied()).then_some(FontGlyphFallback::Semantic(SourceGlyphFallback {
            family,
            semantic,
            intrinsic_italic,
        }));
    }
    if family != FONT_FAMILY
        || !super::relation_arrow_outline::is_piece(glyph)
        || source_covers(family, glyph)
    {
        return None;
    }
    super::relation_arrow_outline::piece(glyph, font_size, baseline).map(FontGlyphFallback::Outline)
}

/// 원본 수식 face 큰 연산자 PUA의 전진(px). 본문의 1.8배를 논리 크기(2px 짝수 격자)로
/// 맞춘 뒤 hmtx 전진을 반올림한다. 한글 2020 HancomEQN `{sum}` 32개 크기 실측과 모두 같고,
/// 곱(10pt HYhwpEQ 18px)도 재조판본 폭과 같다.
pub(super) fn big_operator_advance(ch: char, fs: f64, dpi: f64) -> Option<f64> {
    let (_, advance) = glyph(ch, Role::BigOperator)?;
    let logical_size = (fs * 1.8 * 48.0 / dpi).round().max(1.0) * 2.0;
    Some((logical_size * f64::from(advance) / 1024.0).round() * dpi / 96.0)
}

/// 원본 수식 face의 논리 글자 크기(2px 짝수 격자)에서 1em 전진.
/// SmallOperator·∴∵가 쓰는 격자와 같다. 출력 DPI와 무관한 물리 폭을 낸다.
pub(super) fn logical_em_advance(fs: f64, dpi: f64) -> f64 {
    (fs * 48.0 / dpi).round().max(1.0) * 2.0 * dpi / 96.0
}

pub(super) fn measure(
    text: &str,
    role: Role,
    fs: f64,
    dpi: f64,
    pad: f64,
    font_family: &'static str,
) -> Option<GlyphRun> {
    if font_family != "HancomEQN" && matches!(role, Role::Greek) {
        return None;
    }
    if text.is_empty() || !fs.is_finite() || fs <= 0.0 || !dpi.is_finite() || dpi <= 0.0 {
        return None;
    }
    let logical_size = if font_family == "HancomEQN" {
        (fs * 48.0 / dpi).round().max(1.0) * 2.0
    } else {
        f64::from(super::font_frame_metrics::logical_size_at_dpi(fs, dpi)?)
    };
    let mut glyphs = String::new();
    let mut positions = Vec::new();
    let mut shears = Vec::new();
    let mut width = pad;
    for ch in text.chars() {
        let (rendered, advance) = glyph(ch, role)?;
        positions.push(width);
        // 독립 Print는 정체 PUA 대문자에 이 행렬을 적용한다.
        // 소문자 PUA는 글리프 자체에 기울임 윤곽이 있다.
        shears.push(
            if matches!(role, Role::Variable { italic: true }) && ch.is_ascii_uppercase() {
                0.333
            } else {
                0.0
            },
        );
        glyphs.push(rendered);
        width += if matches!(role, Role::SmallOperator) {
            // 두 설치 프로그램의 hmtx=1024/1024 및 Windows의 논리 크기
            // 2..128 짝수 격자128조건에서 확인한 한 em 전진이다.
            (logical_size * f64::from(advance) / 1024.0).round() * dpi / 96.0
        } else if font_family == "HancomEQN" {
            super::hancom_eqn_metrics::advance(rendered, fs, dpi)?
        } else if matches!(role, Role::Variable { italic: false }) {
            // 같은 face의 기존 독립 GDI 전진을 실제 glyph 원점에도 소비한다.
            // hmtx의 단순 반올림은 힌팅된 정체 D 등의 다음 글자를 앞당긴다.
            super::layout::measured_roman_advance(&ch.to_string(), fs, dpi).unwrap_or_else(|| {
                (logical_size * f64::from(advance) / 1024.0).round() * dpi / 96.0
            })
        } else {
            (logical_size * f64::from(advance) / 1024.0).round() * dpi / 96.0
        };
        if matches!(role, Role::Operator) && ch == ',' {
            // 독립 Print의 네 크기에서 확인한 수학 쉼표의 오른쪽 간격.
            // glyph 자체의 GDI 전진과 구분하며 쉼표의 표시 원점은 보존한다.
            width += fs * 0.07;
        }
    }
    Some(GlyphRun {
        font_family,
        glyphs,
        positions,
        shears,
        width: width + pad,
        // 정체·ASCII 연산자의 glyph 기준선과 수식 기준선을 구분한다.
        // 저장 컨트롤의 기준선 이동은 개체 전체에 별도로 적용한다.
        baseline_shift: if matches!(role, Role::Variable { italic: false } | Role::DecimalPoint)
            // The PUA percent shares the number glyphs' mathematical baseline.
            // The Unicode triangle/dot literals retain the Roman ascent path.
            || matches!(role, Role::LegacyLiteral) && text != "%"
            || matches!(role, Role::Operator) && text.is_ascii()
        {
            fs * if font_family == "HancomEQN" {
                -0.05
            } else {
                820.0 / 1024.0 - 0.85
            }
        } else {
            0.0
        },
    })
}

/// 독립 확인한 선형 글리프 줄은 자연 크기로 표시한다.
pub(crate) fn is_linear(layout: &super::layout::LayoutBox) -> bool {
    use super::layout::LayoutKind;
    match &layout.kind {
        LayoutKind::HancomGlyphs(_) => true,
        LayoutKind::Row(children) => !children.is_empty() && children.iter().all(is_linear),
        LayoutKind::FontStyle {
            style: super::symbols::FontStyleKind::Roman | super::symbols::FontStyleKind::Italic,
            body,
        } => is_linear(body),
        _ => false,
    }
}

pub(crate) fn is_used(layout: &super::layout::LayoutBox) -> bool {
    !used_font_families(layout).is_empty()
}

pub(crate) fn used_font_families(
    layout: &super::layout::LayoutBox,
) -> std::collections::BTreeSet<&'static str> {
    use super::layout::LayoutKind;
    let mut pending = vec![layout];
    let mut families = std::collections::BTreeSet::new();
    while let Some(item) = pending.pop() {
        match &item.kind {
            LayoutKind::HancomGlyphs(run) => {
                families.insert(run.font_family);
            }
            LayoutKind::FontGlyph { font_family, .. }
                if *font_family == super::legacy_glyphs::FONT_FAMILY =>
            {
                families.insert(*font_family);
            }
            LayoutKind::Row(children) => pending.extend(children),
            LayoutKind::Fraction { numer, denom, .. } => {
                pending.push(numer);
                pending.push(denom);
            }
            LayoutKind::Atop { top, bottom } => {
                pending.push(top);
                pending.push(bottom);
            }
            LayoutKind::Sqrt { index, body } => {
                pending.extend(index.as_deref());
                pending.push(body);
            }
            LayoutKind::Superscript { base, sup } => {
                pending.push(base);
                pending.push(sup);
            }
            LayoutKind::Subscript { base, sub } => {
                pending.push(base);
                pending.push(sub);
            }
            LayoutKind::SubSup { base, sub, sup } => {
                pending.push(base);
                pending.push(sub);
                pending.push(sup);
            }
            LayoutKind::BigOp { sub, sup, .. } => {
                // The original operator glyph is optional. All renderers retain
                // the public operator fallback when that font is unavailable.
                pending.extend(sub.as_deref());
                pending.extend(sup.as_deref());
            }
            LayoutKind::Limit { name, sub, .. } => {
                pending.extend(name.as_deref());
                pending.extend(sub.as_deref());
            }
            LayoutKind::Matrix { cells, .. } => pending.extend(cells.iter().flatten()),
            LayoutKind::Rel { arrow, over, under } => {
                pending.push(arrow);
                pending.push(over);
                pending.extend(under.as_deref());
            }
            LayoutKind::EqAlign { rows } => {
                for (left, right) in rows {
                    pending.push(left);
                    pending.push(right);
                }
            }
            LayoutKind::Paren { body, .. }
            | LayoutKind::Decoration { body, .. }
            | LayoutKind::FontStyle { body, .. } => pending.push(body),
            _ => {}
        }
    }
    families
}
