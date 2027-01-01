//! 실제 SFNT 평균 폭으로 실현한 GDI 고정 pitch와 원본 Dx를 연결한다.

use ttf_parser::Face;

pub(super) struct FontMetrics<'a> {
    face: Face<'a>,
    em: f64,
    average: f64,
    /// 비례 글꼴은 글리프마다 장치 폭을 구하므로 평균 폭이 없다.
    pixel_average: Option<f64>,
    sx: f64,
    sy: f64,
    synthetic_bold: bool,
}

impl<'a> FontMetrics<'a> {
    pub(super) fn new(
        bytes: &'a [u8],
        index: u32,
        source_font: [f64; 6],
        scale: (f64, f64),
        fixed_hangul: bool,
    ) -> Option<Self> {
        let face = Face::parse(bytes, index).ok()?;
        // 명시 폭·회전·italic·가변 face의 실현을 같은 규칙으로 추측하지 않는다.
        if source_font[0] >= 0.0
            || source_font[1..4] != [0.0; 3]
            || source_font[5] != 0.0
            || face.is_variable()
            || face.tables().glyf.is_none()
            || scale.0 <= 0.0
            || scale.1 <= 0.0
        {
            return None;
        }
        // OS/2의 xAvgCharWidth는 version 다음 signed int16이다.
        // 프로그램 바이트를 직접 읽으며 family 이름별 평균 폭 표를 만들지 않는다.
        let os2 = face
            .raw_face()
            .table(ttf_parser::Tag::from_bytes(b"OS/2"))?;
        let average = f64::from(i16::from_be_bytes(os2.get(2..4)?.try_into().ok()?));
        if fixed_hangul && average * 2.0 != f64::from(face.units_per_em()) {
            return None;
        }
        let em = -source_font[0];
        let pixel_average = (em * scale.0 * average / f64::from(face.units_per_em())).round();
        let fixed = face.is_monospaced() || fixed_hangul;
        if fixed && (average <= 0.0 || pixel_average <= 0.0) {
            return None;
        }
        let synthetic_bold = source_font[4] >= 600.0 && face.weight().to_number() < 600;
        Some(Self {
            face,
            em,
            average,
            pixel_average: fixed.then_some(pixel_average),
            sx: scale.0,
            sy: scale.1,
            synthetic_bold,
        })
    }

    pub(super) fn advance(&self, text: &str, dx: f64) -> Option<f64> {
        let mut chars = text.chars();
        let glyph = self.face.glyph_index(chars.next()?)?;
        if chars.next().is_some() {
            return None;
        }
        let source_width = f64::from(self.face.glyph_hor_advance(glyph)?);
        if source_width <= 0.0 || !dx.is_finite() {
            return None;
        }
        let units = f64::from(self.face.units_per_em());
        let physical_width = match self.pixel_average {
            Some(pixels) => pixels * source_width / self.average,
            None => self.em * self.sx * source_width / units,
        }
        .round()
            + f64::from(u8::from(self.synthetic_bold));
        let gdi_width = (physical_width / self.sx).round();
        let intrinsic = (1000.0 * source_width / units).round();
        if dx == gdi_width {
            return Some(self.em * intrinsic / 1000.0);
        }
        let normalized = (gdi_width * self.sx / self.sy * 1000.0 / self.em).round();
        // PDF의 %.1f 직렬화와 같은 최근접 짝수 반올림이다. 원본 Dx의
        // 정수 곱셈을 먼저 수행해 1/4 경계에 나눗셈 오차를 더하지 않는다.
        let adjustment = ((normalized - dx * 1000.0 / self.em) * 10.0).round_ties_even() / 10.0;
        Some(self.em * (intrinsic - adjustment) / 1000.0)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Script {
    Hangul,
    Ideograph,
    Kana,
    CjkSymbol,
    Squared,
    Enclosed,
    Other,
}

/// ASCII 숫자와 문장 부호는 자기 문자 종류가 없어 `None`이다.
fn script(ch: char) -> Option<Script> {
    Some(match ch {
        '\u{1100}'..='\u{11ff}'
        | '\u{3130}'..='\u{318f}'
        | '\u{3200}'..='\u{321e}'
        | '\u{3260}'..='\u{327f}'
        | '\u{ac00}'..='\u{d7a3}' => Script::Hangul,
        '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' => {
            Script::Ideograph
        }
        '\u{3040}'..='\u{30ff}' => Script::Kana,
        '\u{3000}'..='\u{303f}' => Script::CjkSymbol,
        '\u{3300}'..='\u{33ff}' => Script::Squared,
        '\u{2460}'..='\u{24ff}' => Script::Enclosed,
        _ if ch.is_ascii() && !ch.is_ascii_alphabetic() => return None,
        _ => Script::Other,
    })
}

/// 한컴 2020 Print는 문자 종류가 바뀌는 자리에서 글자 묶음을 나누고 묶음마다 원본 Dx의
/// 누적 자리에서 다시 시작한다. 다시 센 전진은 묶음 안에서만 쌓인다.
///
/// 빈칸은 앞 묶음에 남는다. ASCII 숫자와 문장 부호는 앞 묶음에 붙되 한글 뒤에서는 새 묶음을
/// 열고, 그 묶음은 뒤따르는 한글 아닌 문자를 받아들인다.
pub(super) fn starts_run(text: impl IntoIterator<Item = char>) -> Vec<bool> {
    // 바깥은 묶음의 유무, 안은 확정된 문자 종류다.
    let mut run: Option<Option<Script>> = None;
    let mut only_spaces = true;
    text.into_iter()
        .map(|ch| {
            if ch == ' ' {
                run = run.or(Some(None));
                return false;
            }
            let next = script(ch);
            let starts = match (run, next) {
                (None, _) => false,
                (Some(None), Some(Script::Hangul)) => !only_spaces,
                (Some(None), _) => false,
                (Some(Some(current)), None) => current == Script::Hangul,
                (Some(Some(current)), Some(next)) => current != next,
            };
            only_spaces = false;
            run = Some(match (starts, run.flatten(), next) {
                (false, Some(current), None) => Some(current),
                _ => next,
            });
            starts
        })
        .collect()
}
