//! 실제 수식 face의 글리프와 전진을 측정 결과에 보존한다.
use super::{estimate_text_width, glyph_advances, EqLayout, LayoutBox, LayoutKind};

impl EqLayout {
    /// 소수점은 숫자와 다른 잉크 기준선에서 렌더링하면서 같은 줄을 전진한다.
    pub(super) fn layout_decimal(&self, text: &str, fs: f64) -> Option<LayoutBox> {
        if !self.hancom_math_face || self.legacy_math_face || !text.contains('.') {
            return None;
        }
        use super::super::hancom_glyphs::Role;
        let mut children = Vec::with_capacity(text.len());
        let mut width = 0.0;
        for ch in text.chars() {
            let mut encoded = [0; 4];
            let role = if ch == '.' {
                Role::DecimalPoint
            } else {
                Role::Number
            };
            let mut glyph =
                self.layout_hancom_glyphs(ch.encode_utf8(&mut encoded), role, fs, 0.0)?;
            glyph.x = width;
            width += glyph.width;
            children.push(glyph);
        }
        Some(LayoutBox {
            font_size: fs,
            x: 0.0,
            y: 0.0,
            width,
            height: fs,
            baseline: fs * super::TEXT_BASELINE,
            kind: LayoutKind::Row(children),
        })
    }

    /// 독립 Print의 HYhwpEQ·HancomEQN 첨자는 명목 크기의 0.68배다.
    /// 다른 face의 계약과 실제 자식 상자의 글자 크기는 보존한다.
    pub(super) fn script_font_size(&self, fs: f64) -> f64 {
        if self.legacy_ole {
            return (fs * 0.625).round().max(1.0);
        }
        fs * if self.legacy_math_face {
            // 같은 스크립트의 빈 버전/Version 60을 독립 Print로 대조한 표시 세대.
            0.64
        } else if self.hancom_math_face || self.hancom_eqn {
            0.68
        } else {
            super::SCRIPT_SCALE
        }
    }

    /// 정상 한컴 Print의 네 크기에서 본문 기준선과 분수선 중심을 대조한 축.
    /// HYhwpEQ의 0.3285em과 HancomEQN의 실제 분수선 중심을 구분한다.
    /// 원본의 논리 축과 표시 글꼴의 TeX 축을 서로 대신하지 않는다.
    pub(super) fn math_axis_height(&self, fs: f64) -> f64 {
        fs * if self.hancom_eqn {
            // HancomEQN 분수선의 bbox 중심 619/1024와 원래 0.3em 원점.
            619.0 / 1024.0 - 0.3
        } else if self.hancom_math_face {
            0.3285
        } else {
            super::AXIS_HEIGHT
        }
    }

    pub(super) fn layout_hancom_glyphs(
        &self,
        text: &str,
        role: super::super::hancom_glyphs::Role,
        fs: f64,
        pad: f64,
    ) -> Option<LayoutBox> {
        if self.legacy_math_face {
            if self.variable_bold {
                return None;
            }
            let frame = if self.implicit_legacy_font {
                super::super::legacy_glyphs::AdvanceFrame::ImplicitLegacy
            } else {
                super::super::legacy_glyphs::AdvanceFrame::OriginalChar
            };
            let mut run =
                super::super::legacy_glyphs::measure(text, role, fs, self.dpi, pad, frame)?;
            if self.implicit_legacy_font {
                // 독립 Print에서 같은 행의 수학 본체는 한글 대체보다 위에 놓인다.
                run.baseline_shift = -fs * 0.06;
                return Some(LayoutBox {
                    font_size: fs,
                    x: 0.0,
                    y: 0.0,
                    width: run.width,
                    height: fs * 1.2,
                    baseline: fs * 1.2 * 0.84,
                    kind: LayoutKind::HancomGlyphs(run),
                });
            }
            return Some(LayoutBox {
                font_size: fs,
                x: 0.0,
                y: 0.0,
                width: run.width,
                height: fs,
                baseline: fs * super::TEXT_BASELINE,
                kind: LayoutKind::HancomGlyphs(run),
            });
        }
        if !self.hancom_latin {
            return None;
        }
        // 단일 세로선의 현대 HYhwpEQ 슬롯은 옛 OLE의 한 em 구분자나
        // 별개의 HancomEQN 및 레거시 저장 전진에 적용하지 않는다.
        if text == "|" && (self.hancom_eqn || self.legacy_ole || self.legacy_hft_metrics) {
            return None;
        }
        let family = if self.hancom_eqn {
            "HancomEQN"
        } else {
            super::super::hancom_glyphs::FONT_FAMILY
        };
        let mut run = super::super::hancom_glyphs::measure(text, role, fs, self.dpi, pad, family)?;
        if self.legacy_hft_metrics
            && ((matches!(role, super::super::hancom_glyphs::Role::Operator)
                && matches!(text, "+" | "-" | "=" | "×"))
                || (matches!(role, super::super::hancom_glyphs::Role::LegacyLiteral)
                    && text == "%"))
        {
            // Legacy HFT operator slots are independent of the TTF glyph's
            // outline advance (Print: =/+/-/% full em; TIMES .68em).
            run.width = self.text_width(text, fs, false);
        }
        let baseline = if self.legacy_ole {
            run.baseline_shift = 0.0;
            (fs * super::TEXT_BASELINE).round()
        } else {
            fs * super::TEXT_BASELINE
        };
        Some(LayoutBox {
            font_size: fs,
            x: 0.0,
            y: 0.0,
            width: run.width,
            height: fs,
            baseline,
            kind: LayoutKind::HancomGlyphs(run),
        })
    }

    pub(super) fn layout_function(&self, name: &str, fs: f64) -> LayoutBox {
        if self.legacy_math_face {
            if let Some(body) = self.layout_hancom_glyphs(
                name,
                super::super::hancom_glyphs::Role::Variable { italic: false },
                fs,
                0.0,
            ) {
                return body;
            }
        }
        if self.hancom_eqn {
            if let Some(body) = self.layout_hancom_glyphs(
                name,
                super::super::hancom_glyphs::Role::Variable { italic: false },
                fs,
                0.0,
            ) {
                return body;
            }
        }
        if self.hancom_math_face && !self.variable_bold {
            if let Some(body) = super::source_font_text::layout(
                name,
                fs,
                self.dpi,
                false,
                false,
                self.source_variable_glyphs,
            ) {
                return LayoutBox {
                    font_size: fs,
                    x: 0.0,
                    y: 0.0,
                    width: body.width,
                    height: body.height,
                    baseline: body.baseline,
                    kind: LayoutKind::FontStyle {
                        style: super::FontStyleKind::Roman,
                        body: Box::new(body),
                    },
                };
            }
        }
        let w = glyph_advances::text_width(name, fs)
            .unwrap_or_else(|| estimate_text_width(name, fs, false));
        LayoutBox {
            font_size: fs,
            x: 0.0,
            y: 0.0,
            width: w + fs * 0.02,
            height: fs,
            baseline: fs * 0.8,
            kind: LayoutKind::Function(name.to_string()),
        }
    }
}
