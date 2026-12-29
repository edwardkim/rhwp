//! 셀의 글줄이 직접 그린 그림의 위·아래 캡션을 놓는다.

use super::super::{
    CaptionControlKind, CaptionOwner, CellContext, CellPathEntry, PageLayoutContext,
};
use super::LayoutEngine;
use crate::model::bin_data::BinDataContent;
use crate::model::image::Picture;
use crate::model::shape::CaptionDirection;
use crate::renderer::hwpunit_to_px;
use crate::renderer::page_layout::LayoutRect;
use crate::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use crate::renderer::style_resolver::ResolvedStyleSet;

fn line_picture_box(node: &RenderNode, paragraph: usize, control: usize) -> Option<BoundingBox> {
    match &node.node_type {
        RenderNodeType::Image(image)
            if image.control_index == Some(control) && image.cell_para_index == Some(paragraph) =>
        {
            Some(node.bbox)
        }
        // 안쪽 표의 칸은 자기 문단 번호를 따로 쓴다.
        RenderNodeType::Table(_) => None,
        _ => node
            .children
            .iter()
            .find_map(|child| line_picture_box(child, paragraph, control)),
    }
}

impl LayoutEngine {
    /// 글자 사이의 그림은 글줄 조판이 그림 노드만 내고, 저장 줄 높이가 캡션 자리를 함께
    /// 담는다. 칸 안에서는 그 그림 상자를 기준으로 캡션을 이어 그린다(문서 이슈 #346 24쪽:
    /// 공백 사이에 놓인 휴대 전화 화면 네 장과 그 아래 캡션).
    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer::layout) fn layout_line_owned_cell_picture_caption(
        &self,
        tree: &mut PageLayoutContext,
        cell_node: &mut RenderNode,
        picture: &Picture,
        container: &LayoutRect,
        bin_data_content: &[BinDataContent],
        section: usize,
        paragraph: usize,
        control: usize,
        cell_context: Option<&CellContext>,
        styles: &ResolvedStyleSet,
    ) {
        let Some(caption) = picture.caption.as_ref().filter(|caption| {
            matches!(
                caption.direction,
                CaptionDirection::Top | CaptionDirection::Bottom
            )
        }) else {
            return;
        };
        let Some(frame) = cell_node
            .children
            .iter()
            .find_map(|child| line_picture_box(child, paragraph, control))
        else {
            return;
        };
        let spacing = hwpunit_to_px(i32::from(caption.spacing), self.dpi);
        let top = if caption.direction == CaptionDirection::Top {
            frame.y - spacing - self.calculate_caption_height(&picture.caption, styles)
        } else {
            frame.y + frame.height + spacing
        };
        let (left, width) = crate::renderer::layout::utils::picture_caption_span(
            picture,
            caption,
            frame.x,
            frame.width,
            self.dpi,
        );
        let context = cell_context.cloned().map(|mut context| {
            context.path.push(CellPathEntry {
                control_index: control,
                cell_index: 0,
                cell_para_index: 0,
                text_direction: 0,
            });
            context
        });
        let owner = CaptionOwner::new(
            Some(section),
            cell_context.map(|context| context.parent_para_index),
            Some(control),
            CaptionControlKind::Image,
        );
        self.layout_caption(
            tree,
            cell_node,
            caption,
            styles,
            container,
            left,
            width,
            top,
            bin_data_content,
            context,
            owner,
        );
    }
}
