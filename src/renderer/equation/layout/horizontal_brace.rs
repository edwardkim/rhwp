//! UNDERBRACE의 본문·중괄호·설명을 한 상자에 배치한다.

use super::{EqLayout, EqNode, LayoutBox, LayoutKind};

impl EqLayout {
    /// 본문 아래끝에서 설명 글줄까지는 0.35em 이고(관계 화살표의 축 띠와 같다), 중괄호는 본문과
    /// 설명 가운데 넓은 쪽의 폭을 덮는다. 기준선은 본문의 것이다. 한컴 2020 Print와 저장 상자
    /// 높이(문서 #649 107·108쪽의 세 수식)로 확인했다.
    pub(super) fn layout_under_brace(
        &self,
        body: &EqNode,
        label: Option<&EqNode>,
        fs: f64,
    ) -> LayoutBox {
        let mut body = self.matrix_row_box(self.layout_node(body, fs), fs);
        let label_fs = self.script_font_size(fs);
        let mut label =
            label.map(|node| self.matrix_row_box(self.layout_node(node, label_fs), label_fs));
        let width = body
            .width
            .max(label.as_ref().map_or(0.0, |node| node.width));
        body.x = (width - body.width) / 2.0;
        body.y = 0.0;
        let band = fs * 0.35;
        let brace = LayoutBox {
            font_size: fs,
            x: 0.0,
            y: body.height,
            width,
            height: band,
            baseline: 0.0,
            kind: LayoutKind::FontGlyph {
                text: super::super::symbols::UNDER_BRACE.to_owned(),
                font_family: super::super::hancom_glyphs::FONT_FAMILY,
                outline: Some(super::super::horizontal_brace_outline::under(width, fs)),
                paint: None,
            },
        };
        let mut height = body.height + band;
        if let Some(node) = &mut label {
            node.x = (width - node.width) / 2.0;
            node.y = height;
            height += node.height;
        }
        LayoutBox {
            font_size: fs,
            x: 0.0,
            y: 0.0,
            width,
            height,
            baseline: body.baseline,
            kind: LayoutKind::Rel {
                arrow: Box::new(brace),
                over: Box::new(body),
                under: label.map(Box::new),
            },
        }
    }
}
