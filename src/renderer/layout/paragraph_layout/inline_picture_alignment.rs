//! 한 줄 소유 그림·도형의 상자를 공통 글줄 기준선에 맞춘다.

use super::{tac_object_box_height_px, tac_picture_outer_margins_px};
use crate::model::{
    bin_data::BinDataContent,
    control::Control,
    image::Picture,
    paragraph::Paragraph,
    shape::{CaptionDirection, ShapeObject},
};
use crate::renderer::hwpunit_to_px;
use crate::renderer::layout::{CellContext, LayoutEngine};
use crate::renderer::page_layout::LayoutRect;
use crate::renderer::render_tree::{
    CaptionControlKind, CaptionOwner, PageLayoutContext, RenderNode,
};
use crate::renderer::style_resolver::ResolvedStyleSet;

impl LayoutEngine {
    pub(super) fn inline_picture_top(
        &self,
        para: Option<&Paragraph>,
        styles: &ResolvedStyleSet,
        line_offsets: &[(usize, f64, usize)],
        line_y: f64,
        baseline: f64,
        picture: &Picture,
    ) -> f64 {
        // 줄 구성에 제공한 상자로 정렬한다. Paper/Page 비율의 인쇄 크기로
        // 다시 계산하면 저장 줄의 기준선과 서로 다른 크기를 빼게 된다.
        let box_height = self.inline_picture_box_height(picture);
        self.inline_object_top(para, styles, line_offsets, line_y, baseline, box_height)
    }

    /// 표 칸의 글줄이 직접 그리는 그림의 위·아래 캡션을 놓고, 그림이 내려갈 거리를 돌려준다.
    ///
    /// 줄 상자([`Self::inline_picture_top`])는 이미 캡션을 품는다. 본문 그림은 뒤의 그림 항목이
    /// 캡션을 그리지만, 칸의 그림 패스는 글줄이 그린 그림을 건너뛰므로 여기서 함께 그린다.
    /// `top`은 캡션을 품은 상자의 위끝(바깥 위 여백 안쪽), `size`는 그림의 표시 크기다.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn layout_cell_inline_picture_caption(
        &self,
        tree: &mut PageLayoutContext,
        line_node: &mut RenderNode,
        picture: &Picture,
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        cell_ctx: Option<&CellContext>,
        (left, top): (f64, f64),
        (width, height): (f64, f64),
        bin_data_content: &[BinDataContent],
        (section_index, para_index, control_index): (usize, usize, usize),
    ) -> f64 {
        let (Some(cell_ctx), Some(caption)) = (cell_ctx, picture.caption.as_ref()) else {
            return 0.0;
        };
        // 캡션 문단 안 그림의 아래 캡션은 캡션 조판이 그린다.
        if super::is_caption_cell_context(Some(cell_ctx)) {
            return 0.0;
        }
        let spacing = hwpunit_to_px(i32::from(caption.spacing), self.dpi);
        let (caption_top, picture_shift) = match caption.direction {
            CaptionDirection::Top => (
                top,
                self.calculate_caption_height(&picture.caption, styles) + spacing,
            ),
            CaptionDirection::Bottom => (top + height + spacing, 0.0),
            CaptionDirection::Left | CaptionDirection::Right => return 0.0,
        };
        let (span_left, span_width) = crate::renderer::layout::utils::picture_caption_span(
            picture, caption, left, width, self.dpi,
        );
        let mut caption_ctx = cell_ctx.clone();
        caption_ctx
            .path
            .push(crate::renderer::layout::CellPathEntry {
                control_index,
                cell_index: 0,
                cell_para_index: 0,
                text_direction: 0,
            });
        self.layout_caption(
            tree,
            line_node,
            caption,
            styles,
            col_area,
            span_left,
            span_width,
            caption_top,
            bin_data_content,
            Some(caption_ctx),
            CaptionOwner::new(
                Some(section_index),
                Some(para_index),
                Some(control_index),
                CaptionControlKind::Image,
            ),
        );
        picture_shift
    }

    pub(super) fn inline_shape_top(
        &self,
        para: Option<&Paragraph>,
        styles: &ResolvedStyleSet,
        line_offsets: &[(usize, f64, usize)],
        line_y: f64,
        baseline: f64,
        shape: &ShapeObject,
        bin_data_content: Option<&[BinDataContent]>,
    ) -> f64 {
        // 구형 수식 편집기 OLE의 Contents 글줄은 저장 호스트의 상단을
        // 원점으로 사용한다. 일반 OLE 미리보기와 도형은 개체 기준선을 유지한다.
        if let ShapeObject::Ole(ole) = shape {
            if bin_data_content
                .and_then(|items| super::find_bin_data_bytes(items, ole.bin_data_id as u16))
                .and_then(|bytes| crate::parser::ole_container::parse_ole_container(&bytes))
                .is_some_and(|container| {
                    !container.has_preview()
                        && !container.has_ooxml_chart()
                        && container.native_image.is_none()
                        && container
                            .raw_contents
                            .as_deref()
                            .and_then(crate::parser::ole_container::parse_equation_contents_script)
                            .is_some()
                })
            {
                return line_y;
            }
        }
        self.inline_object_top(
            para,
            styles,
            line_offsets,
            line_y,
            baseline,
            self.inline_shape_box_height(shape),
        )
    }

    fn inline_object_top(
        &self,
        para: Option<&Paragraph>,
        styles: &ResolvedStyleSet,
        line_offsets: &[(usize, f64, usize)],
        line_y: f64,
        baseline: f64,
        box_height: f64,
    ) -> f64 {
        // HWP 5.0 표 44의 줄 안 정렬점이다. 글꼴 기준인 상자의 어센트와
        // 실제 줄 기준선을 맞추며, 도형을 문단 top이나 상자 하단에 다시 붙이지 않는다.
        let alignment = para
            .and_then(|p| styles.para_styles.get(p.para_shape_id as usize))
            .map_or(0, |style| style.vertical_alignment);
        let ascent_ratio = crate::renderer::composer::inline_picture_ascent_ratio(alignment);
        let baseline = if baseline > 0.0 {
            baseline
        } else {
            // 기준선 없는 줄도 같은 줄에 소속한 개체 상자만 소비한다.
            let tallest = line_offsets
                .iter()
                .filter_map(|(_, _, control)| match para?.controls.get(*control)? {
                    Control::Picture(picture) => Some(self.inline_picture_box_height(picture)),
                    Control::Shape(shape) => Some(self.inline_shape_box_height(shape)),
                    _ => None,
                })
                .fold(box_height, f64::max);
            tallest * ascent_ratio
        };
        line_y + baseline - box_height * ascent_ratio
    }

    fn inline_shape_box_height(&self, shape: &ShapeObject) -> f64 {
        let [_, _, top, bottom] = crate::renderer::composer::inline_shape_outsets_hu(shape);
        tac_object_box_height_px(
            hwpunit_to_px(shape.flow_height_hu(), self.dpi),
            &crate::renderer::composer::shape_caption_for_layout(shape),
            self.dpi,
        ) + hwpunit_to_px(top, self.dpi)
            + hwpunit_to_px(bottom, self.dpi)
    }

    fn inline_picture_box_height(&self, picture: &Picture) -> f64 {
        let (_, height_hu) = crate::renderer::composer::inline_picture_size_hu(picture);
        let (_, _, top, bottom) = tac_picture_outer_margins_px(picture, self.dpi);
        tac_object_box_height_px(
            hwpunit_to_px(height_hu, self.dpi),
            &picture.caption,
            self.dpi,
        ) + top
            + bottom
    }
}
