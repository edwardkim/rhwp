//! 조판에서 이미 흡수한 빈 문단의 편집용 문단부호와 커서 소속을 보존한다.

use super::paragraph_layout::paragraph_active_text_style;
use super::*;

impl LayoutEngine {
    /// 흡수한 빈 글머리표 문단의 저장 줄이 문단 머리를 갖고 본문 안에 들어가는지.
    pub(super) fn hidden_bullet_line_fits(
        &self,
        para: &Paragraph,
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        flow_y: f64,
    ) -> bool {
        let [line] = para.line_segs.as_slice() else {
            return false;
        };
        let head = crate::model::paragraph::LineSeg::TAG_PARAGRAPH_HEAD;
        let synthetic = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
        para.controls.is_empty()
            && line.tag & head != 0
            && line.tag & synthetic == 0
            && styles
                .para_styles
                .get(para.para_shape_id as usize)
                .is_some_and(|style| {
                    style.head_type == HeadType::Bullet
                        && flow_y
                            + style.spacing_before.max(0.0)
                            + hwpunit_to_px(line.line_height, self.dpi)
                            <= col_area.y + col_area.height + 0.5
                })
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn layout_hidden_paragraph_marker(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        para: &Paragraph,
        marker_text: &str,
        composed: &ComposedParagraph,
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        flow_y: f64,
        section_index: usize,
        para_index: usize,
    ) {
        // hidden_empty_paras의 소유 문단은 물리 줄을 예약하지 않는다. 일반 문단
        // 배치를 다시 호출하면 저장 vpos와 앞 간격을 재소비하고 조판과 달라진다.
        // 편집 표시의 크기는 원본 글자모양에서 얻고 흐름 원점은 그대로 소비한다.
        let (style, char_shape_id) = paragraph_active_text_style(styles, Some(para), 0);
        let height = style.font_size;
        let baseline = height * 0.85;
        let para_style = styles.para_styles.get(composed.para_style_id as usize);
        let left = para_style.map_or(0.0, |s| {
            crate::renderer::equation_tac_flow::paragraph_effective_margin_left(
                s.margin_left,
                s.indent,
                0,
            )
        });
        let right = para_style.map_or(0.0, |s| s.margin_right);
        let width = col_area.width - left - right;
        let x = col_area.x
            + left
            + match para_style.map(|s| s.alignment) {
                Some(Alignment::Center | Alignment::Distribute) => width / 2.0,
                Some(Alignment::Right) => width,
                _ => 0.0,
            };
        let mut line = RenderNode::new(
            tree.next_id(),
            RenderNodeType::TextLine(TextLineNode::with_para(
                height,
                baseline,
                section_index,
                para_index,
            )),
            BoundingBox::new(x, flow_y, 0.0, height),
        )
        .with_editor_only();
        line.children.push(RenderNode::new(
            tree.next_id(),
            RenderNodeType::TextRun(TextRunNode {
                // 흡수한 문단은 원문 공백 오프셋을 보존한다. 묶음의 시작 캐럿만 필요한
                // 경우에는 빈 문자열을 받아 원문에 없는 표시 내용을 생산하지 않는다.
                text: marker_text.to_owned(),
                style,
                char_shape_id,
                para_shape_id: Some(composed.para_style_id),
                section_index: Some(section_index),
                para_index: Some(para_index),
                char_start: Some(0),
                cell_context: None,
                is_para_end: true,
                is_line_break_end: false,
                rotation: 0.0,
                is_vertical: false,
                char_overlap: None,
                border_fill_id: 0,
                baseline,
                field_marker: FieldMarkerType::None,
                layout_positions: None,
                display_text: None,
            }),
            BoundingBox::new(x, flow_y, 0.0, height),
        ));
        col_node.children.push(line);
    }
}
