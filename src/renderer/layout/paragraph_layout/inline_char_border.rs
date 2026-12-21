//! 글자처럼 놓은 수식의 칸과 글자 조각을 실제 전진 순서로 묶는다.
//! 같은 줄에서 같은 테두리가 맞닿으면 수식 양옆에 구분선을 만들지 않는다.
use super::super::border_rendering::{create_box_border_line_nodes, text_border_is_drawn};
use super::{BoundingBox, Control, PageLayoutContext, Paragraph, RenderNode, ResolvedStyleSet};

pub(super) fn paint(
    tree: &mut PageLayoutContext,
    line: &mut RenderNode,
    styles: &ResolvedStyleSet,
    id: u16,
    bounds: BoundingBox,
) {
    let Some(style) = id
        .checked_sub(1)
        .and_then(|i| styles.border_styles.get(usize::from(i)))
    else {
        return;
    };
    let x = bounds.x;
    let y = bounds.y;
    let right = x + bounds.width;
    let bottom = y + bounds.height;
    for (index, (x1, y1, x2, y2)) in [
        (x, y, x, bottom),
        (right, y, right, bottom),
        (x, y, right, y),
        (x, bottom, right, bottom),
    ]
    .into_iter()
    .enumerate()
    {
        let edge = &style.borders[index];
        if text_border_is_drawn(edge) {
            line.children.extend(create_box_border_line_nodes(
                tree,
                edge,
                matches!(index, 1 | 3),
                x1,
                y1,
                x2,
                y2,
            ));
        }
    }
}

pub(super) struct EquationBorders<'a> {
    para: &'a Paragraph,
    styles: &'a ResolvedStyleSet,
    positions: Option<Vec<u32>>,
    last_right: Option<f64>,
    boxes: Vec<(u16, BoundingBox)>,
}

impl<'a> EquationBorders<'a> {
    pub(super) fn for_line(
        para: Option<&'a Paragraph>,
        styles: &'a ResolvedStyleSet,
        slots: &[(usize, f64, usize)],
    ) -> Option<Self> {
        let para = para?;
        // 표·그림 등 별도 장식 경로를 가진 줄의 계약은 유지한다.
        if slots.is_empty()
            || !slots
                .iter()
                .all(|&(_, _, ci)| matches!(para.controls.get(ci), Some(Control::Equation(_))))
        {
            return None;
        }
        let visible = para.char_shapes.iter().any(|r| {
            styles
                .char_styles
                .get(r.char_shape_id as usize)
                .and_then(|s| s.border_fill_id.checked_sub(1))
                .and_then(|i| styles.border_styles.get(usize::from(i)))
                .is_some_and(|s| s.borders.iter().any(text_border_is_drawn))
        });
        visible.then(|| Self {
            para,
            styles,
            positions: (para.char_shapes.len() > 1).then(|| para.control_utf16_positions()),
            last_right: None,
            boxes: Vec::new(),
        })
    }

    pub(super) fn equation(&mut self, control: usize, bounds: BoundingBox) {
        // 제어 뒤의 글자가 이미 다른 글자 모양일 수 있다.
        let raw = self
            .positions
            .as_ref()
            .and_then(|p| p.get(control))
            .copied()
            .unwrap_or(0);
        let refs = &self.para.char_shapes;
        let index = refs
            .partition_point(|s| s.start_pos <= raw)
            .saturating_sub(1);
        let id = refs
            .get(index)
            .and_then(|r| self.styles.char_styles.get(r.char_shape_id as usize))
            .map_or(0, |s| s.border_fill_id);
        self.push(id, bounds);
    }

    pub(super) fn push(&mut self, id: u16, bounds: BoundingBox) {
        if id == 0 {
            self.last_right = None;
            return;
        }
        if bounds.width <= 0.0 {
            return;
        }
        // 합친 폭에서 역산하면 반올림 때문에 이어진 조각에도 경계가 생긴다.
        let right = bounds.x + bounds.width;
        let previous_right = self.last_right.replace(right);
        if let Some((old, rect)) = self.boxes.last_mut() {
            if *old == id
                && rect.y == bounds.y
                && rect.height == bounds.height
                && previous_right == Some(bounds.x)
            {
                rect.width = right - rect.x;
                return;
            }
        }
        self.boxes.push((id, bounds));
    }

    pub(super) fn finish(self, tree: &mut PageLayoutContext, line: &mut RenderNode, baseline: f64) {
        for (id, mut bounds) in self.boxes {
            // 한컴 2020 Print의 수식 혼합 글자 테두리는 일반 85% 어센트로
            // 줄 상자를 잡는다. 수식 기준선이 그보다 높으면 글자와 같은
            // 기준선까지 테두리를 아래로 옮긴다. 70%·85%는 원점을 유지한다.
            // 2400/2962/3500HU, 기준선 70/85/94% 대조에서 확인한 규칙이다.
            bounds.y += (baseline - bounds.height * 0.85).max(0.0);
            paint(tree, line, self.styles, id, bounds);
        }
    }
}
