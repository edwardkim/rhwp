//! 구분자 선택·논리 슬롯이 정한 동일한 표시 윤곽을 각 backend에 전달한다.
use super::super::GlyphOutlineCommand;
use super::EqLayout;

/// BMATRIX와 LEFT/RIGHT가 공유하는 HYhwpEQ 신축 대괄호. 양끝 사이에서 세로획만 늘어난다.
fn stretch_bracket_outline(height: f64, fs: f64, right: bool) -> Vec<GlyphOutlineCommand> {
    use GlyphOutlineCommand::{Close, Line, Move};
    // 독립 Print의 UPM 1024 양끝 잉크 상자와 글줄 가장자리 여백.
    // 사설 글꼴 윤곽의 복사 없이 직선 세 획을 하나의 면으로 연결한다.
    let unit = fs / 1024.0;
    let top = fs * 0.8 - 751.0 * unit;
    let bottom = height - fs * 0.2 + 156.0 * unit;
    let stroke = 61.0 * unit;
    let point = |x, y| (if right { 512.0 - x } else { x } * unit, y);
    vec![
        Move(point(225.0, top)),
        Line(point(451.0, top)),
        Line(point(451.0, top + stroke)),
        Line(point(286.0, top + stroke)),
        Line(point(286.0, bottom - stroke)),
        Line(point(451.0, bottom - stroke)),
        Line(point(451.0, bottom)),
        Line(point(225.0, bottom)),
        Close,
    ]
}

impl EqLayout {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn delimiter_outline(
        &self,
        text: &str,
        width: f64,
        height: f64,
        baseline: f64,
        fs: f64,
        glyph: bool,
    ) -> Option<Vec<GlyphOutlineCommand>> {
        if matches!(text, "{" | "}") {
            Some(if self.hancom_math_face {
                super::super::brace_stretch::source_commands(
                    0.0,
                    0.0,
                    width,
                    height,
                    fs,
                    self.dpi,
                    text == "}",
                )
            } else {
                super::super::brace_stretch::commands(0.0, 0.0, width, height, fs, text == "}")
            })
        } else if self.hancom_math_face
            && text == "|"
            && super::source_font_advance::vertical_slot(fs, self.dpi).is_some()
        {
            super::super::relation_outline::vertical_delimiter_commands(height, fs)
        } else if self.hancom_math_face
            && !self.legacy_math_face
            && !glyph
            && height > fs
            && matches!(text, "[" | "]")
            // 혼합 구분자가 일반 폭으로 배치되면 1/2 em용 획이 본체를 침범한다.
            && width == super::source_font_text::logical_em_advance(0.5, fs, self.dpi)
        {
            Some(stretch_bracket_outline(height, fs, text == "]"))
        } else if self.hancom_math_face && glyph && matches!(text, "(" | ")") {
            super::super::relation_outline::commands(text, fs, self.dpi, baseline)
        } else if self.hancom_math_face && !glyph && matches!(text, "(" | ")") {
            super::super::round_stretch::source_commands(height, fs, self.dpi, text == ")").or_else(
                || {
                    super::super::relation_outline::small_round_commands(
                        height,
                        fs,
                        self.dpi,
                        text == ")",
                    )
                },
            )
        } else {
            None
        }
    }
}
