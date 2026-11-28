//! HYhwpEQ 관계 화살표의 양끝과 신축 가능한 몸통을 한 상자에 배치한다.

use super::{EqLayout, EqNode, FontGlyphPaint, LayoutBox, LayoutKind};

impl EqLayout {
    pub(super) fn layout_hyhwpeq_arrow_relation(
        &self,
        arrow: &str,
        over: &EqNode,
        under: Option<&EqNode>,
        fs: f64,
    ) -> Option<LayoutBox> {
        if !self.hancom_math_face || self.legacy_math_face || !matches!(arrow, "←" | "→" | "↔")
        {
            return None;
        }
        let mut over = self.matrix_row_box(self.layout_node(over, fs), fs);
        let mut under = under.map(|node| self.matrix_row_box(self.layout_node(node, fs), fs));
        let label_width = over
            .width
            .max(under.as_ref().map_or(0.0, |node| node.width));
        let padding = fs / 4.0;
        let width = label_width.max(fs / 2.0) + 2.0 * padding;
        let axis_adjust = fs * 0.35;
        let shaft_baseline = over.height + fs * 0.42;
        over.x = (width - over.width) * 0.5;
        if let Some(node) = &mut under {
            node.x = (width - node.width) * 0.5;
            node.y = over.height + axis_adjust;
        }
        let height = over.height + axis_adjust + under.as_ref().map_or(fs, |node| node.height);
        let left_head = matches!(arrow, "←" | "↔");
        let right_head = matches!(arrow, "→" | "↔");
        // HYhwpEQ cmap E058/E059/E05A의 각 전진은 UPM 1024에서 512다.
        // 머리 좌우의 side bearing과 연결 겹침을 유지하고 몸통 폭만 늘린다.
        let head_width = fs * 0.5;
        let head_bearing = fs * (98.0 / 1024.0);
        let shaft_start = if left_head { fs * 0.2 } else { 0.0 };
        let shaft_end = if right_head {
            width - (head_width - head_bearing)
        } else {
            width
        };
        let shaft_width = shaft_end - shaft_start;
        let part = |glyph: char, x: f64, piece_width: f64, scale_x: f64| LayoutBox {
            font_size: fs,
            x,
            y: 0.0,
            width: piece_width,
            height,
            baseline: shaft_baseline,
            kind: LayoutKind::FontGlyph {
                text: glyph.to_string(),
                font_family: super::super::hancom_glyphs::FONT_FAMILY,
                outline: None,
                paint: Some(FontGlyphPaint {
                    stroke_width: 0.0,
                    scale_x,
                }),
            },
        };
        let mut pieces = Vec::with_capacity(3);
        if left_head {
            pieces.push(part('\u{e058}', -head_bearing, head_width, 1.0));
        }
        pieces.push(part(
            '\u{e059}',
            shaft_start,
            shaft_width,
            shaft_width / head_width,
        ));
        if right_head {
            pieces.push(part('\u{e05a}', shaft_end, head_width, 1.0));
        }
        let baseline = over.height + fs * 0.525;
        let arrow = LayoutBox {
            font_size: fs,
            x: 0.0,
            y: 0.0,
            width,
            height,
            baseline,
            kind: LayoutKind::Row(pieces),
        };
        Some(LayoutBox {
            kind: LayoutKind::Rel {
                arrow: Box::new(arrow),
                over: Box::new(over),
                under: under.map(Box::new),
            },
            font_size: fs,
            x: 0.0,
            y: 0.0,
            width,
            height,
            baseline,
        })
    }
}
