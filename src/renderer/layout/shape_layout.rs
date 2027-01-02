//! 도형/글상자/그룹 개체 레이아웃

mod affine_line;
mod compound_rectangle;
mod connector_style;
mod curve_geometry;
mod line_direction;
mod overlay_textbox;
mod path_stroke_arrows;
mod quarter_arc;
mod source_line_frame;
mod textbox_reflow;

use super::super::composer::{
    captioned_shape_height_px, compose_paragraph, reflow_line_segs, shape_caption_for_layout,
    ComposedParagraph, ParagraphBox,
};
use super::super::page_layout::LayoutRect;
use super::super::pagination::PageItem;
use super::super::render_tree::*;
use super::super::style_resolver::ResolvedStyleSet;
use super::super::{
    hwpunit_to_px, px_to_hwpunit, PathCommand, ShapeStyle, TextStyle, HWPUNIT_PER_INCH,
};
use super::paragraph_layout::{
    center_alignment_excludes_trailing_space, trailing_space_width_after_last_inline_object,
};
use super::text_measurement::{
    estimate_text_width, is_cjk_char, is_vertical_rotate_char, resolved_to_text_style,
    vertical_substitute_char,
};
use super::utils::{
    drawing_to_line_style, drawing_to_shape_style, extract_shape_transform, find_bin_data,
    find_bin_data_bytes,
};
use super::LayoutEngine;
use super::{CellContext, CellPathEntry};

/// 여러 단 걸침 개체의 원본 자리차지 높이와 실제 Square 배제 상자(HU).
/// Square는 폭/높이만 재추정하지 않고 조판이 사용하는 ObjectPlacementFrame 결과를 소비한다.
#[derive(Clone, Default)]
pub(crate) struct PageSpanningFloatFrames {
    pub(crate) topbottom_heights: Vec<i32>,
    pub(crate) square_exclusions: Vec<crate::renderer::layout_frame::FrameExclusion>,
}

/// HWPX의 현재 크기가 0인 묶음에서 자식 변환의 시작점이 모두 묶음 원점에
/// 겹치면, 한컴은 자식을 다시 배치하지 않고 그 외곽을 묶음 크기에 맞춰 그린다.
/// 저장 offset과 원래 폭·높이가 끝점을 입증하는 축만 한 번 늘린다.
/// 글·그림·이미 배치된 자식과 중첩 묶음의 변환은 보존한다.
fn collapsed_group_frame(
    group: &crate::model::shape::GroupShape,
    node: &RenderNode,
) -> Option<[f64; 6]> {
    fn vector_only(node: &RenderNode) -> bool {
        matches!(
            &node.node_type,
            RenderNodeType::Group(_)
                | RenderNodeType::Rectangle(_)
                | RenderNodeType::Ellipse(_)
                | RenderNodeType::Path(_)
        ) && node.children.iter().all(vector_only)
    }
    let sa = &group.shape_attr;
    if sa.group_level != 0
        || !sa.current_width_was_zero
        || !sa.current_height_was_zero
        || group.children.len() < 2
        || group.children.len() != node.children.len()
        || !vector_only(node)
    {
        return None;
    }
    let origin = &node.bbox;
    let mut width = 0.0_f64;
    let mut height = 0.0_f64;
    let mut right = 0_i64;
    let mut bottom = 0_i64;
    for (child, rendered) in group.children.iter().zip(&node.children) {
        let attr = child.shape_attr();
        let b = &rendered.bbox;
        if !attr.current_width_was_zero
            || !attr.current_height_was_zero
            || attr.offset_x < 0
            || attr.offset_y < 0
            || (b.x - origin.x).abs() > 1e-6
            || (b.y - origin.y).abs() > 1e-6
        {
            return None;
        }
        width = width.max(b.width);
        height = height.max(b.height);
        right = right.max(i64::from(attr.offset_x) + i64::from(attr.original_width));
        bottom = bottom.max(i64::from(attr.offset_y) + i64::from(attr.original_height));
    }
    let scale = |measured: f64, target: f64, end: i64, stored: u32| {
        if end == i64::from(stored) && measured > 0.0 && measured < target {
            target / measured
        } else {
            1.0
        }
    };
    let sx = scale(width, origin.width, right, sa.original_width);
    let sy = scale(height, origin.height, bottom, sa.original_height);
    (sx > 1.0 || sy > 1.0).then_some([
        sx,
        0.0,
        0.0,
        sy,
        origin.x * (1.0 - sx),
        origin.y * (1.0 - sy),
    ])
}

/// 묶음의 자식별 글상자 번호를 모든 편집 소비 지점에 같은 원문 순서로 전달한다.
/// 좌표·clip·paint는 변경하지 않는다. 중첩 묶음에서 이미 구분한 자식 번호에는 바깥 오프셋만 더한다.
fn offset_group_textbox_sources(node: &mut RenderNode, depth: usize, offset: usize) {
    fn adjust(ctx: &mut CellContext, depth: usize, offset: usize) {
        if let Some(entry) = ctx.path.get_mut(depth) {
            entry.cell_index += offset;
        }
    }
    if let Some((_, ctx)) = &mut node.textbox_source {
        adjust(ctx, depth, offset);
    }
    let context = match &mut node.node_type {
        RenderNodeType::TextRun(run) => run.cell_context.as_mut(),
        RenderNodeType::Table(table) => table.cell_context.as_mut(),
        RenderNodeType::Image(image) => image.cell_context.as_mut(),
        RenderNodeType::RawSvg(svg) => svg.cell_context.as_mut(),
        RenderNodeType::Placeholder(placeholder) => placeholder.cell_context.as_mut(),
        _ => None,
    };
    if let Some(ctx) = context {
        adjust(ctx, depth, offset);
    }
    if let RenderNodeType::Image(image) = &mut node.node_type {
        if let Some(ctx) = &image.cell_context {
            (
                image.cell_index,
                image.cell_para_index,
                image.outer_table_control_index,
            ) = ctx.last_image_indices();
        }
    }
    for child in &mut node.children {
        offset_group_textbox_sources(child, depth, offset);
    }
}
use crate::model::bin_data::BinDataContent;
use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::model::shape::{Caption, CommonObjAttr, DrawingObjAttr, ShapeObject, TextBox};
use crate::model::shape::{HorzAlign, HorzRelTo, TextWrap, VertAlign, VertRelTo};
use crate::model::style::{Alignment, FillType};

/// 회전과 역회전이 저장 행렬에서 상쇄되어 최종 축 정렬 프레임을 이미 채운 사각형.
fn rectangle_fills_saved_axes(rect: &crate::model::shape::RectangleShape) -> bool {
    let sa = &rect.drawing.shape_attr;
    sa.rotation_angle.rem_euclid(360) != 0
        && sa.has_saved_affine_geometry()
        && sa.render_b == 0.0
        && sa.render_c == 0.0
        && sa.render_sx > 0.0
        && sa.render_sy > 0.0
        && !sa.horz_flip
        && !sa.vert_flip
        && sa.current_width > 0
        && sa.current_height > 0
        && (sa.current_width != rect.common.width || sa.current_height != rect.common.height)
        && (f64::from(sa.original_width) * sa.render_sx).round() == f64::from(rect.common.width)
        && (f64::from(sa.original_height) * sa.render_sy).round() == f64::from(rect.common.height)
}

/// 묶음 자식의 AABB에서 부호 있는 점 좌표 원점과 배율을 복원한다.
/// 음수 축의 원점은 오른쪽/아래쪽 변이다. 상자·텍스트 소속은 이동하지 않고
/// 실제 경로 점에만 대칭을 적용하며 비대각 회전은 기존 affine 경로가 담당한다.
fn group_point_frame(
    sa: &crate::model::shape::ShapeComponentAttr,
    matrix_positioned: bool,
    origin: (f64, f64),
    size: (f64, f64),
    scale: (f64, f64),
) -> (f64, f64, f64, f64) {
    let flip_x = matrix_positioned && sa.render_sx < 0.0;
    let flip_y = matrix_positioned && sa.render_sy < 0.0;
    (
        origin.0 + if flip_x { size.0 } else { 0.0 },
        origin.1 + if flip_y { size.1 } else { 0.0 },
        if flip_x { -scale.0 } else { scale.0 },
        if flip_y { -scale.1 } else { scale.1 },
    )
}

/// 저장한 화살촉이 있으면 모양·크기·끝점 소유를 그대로 사용한다.
/// 연결선 종류의 기본 화살표는 장식 정보가 전혀 없는 생성 경로에만 적용한다.
fn connector_line_style(
    drawing: &DrawingObjAttr,
    link_type: crate::model::shape::LinkLineType,
) -> super::super::LineStyle {
    use super::super::ArrowStyle;
    let style = drawing_to_line_style(drawing);
    if style.start_arrow == ArrowStyle::None && style.end_arrow == ArrowStyle::None {
        connector_style::with_direction(style, link_type)
    } else {
        style
    }
}

/// 공통 접선이 만나는 모서리와 양 끝점으로 ¼타원을 그린다.
fn connector_quarter_ellipse(from: (f64, f64), corner: (f64, f64), to: (f64, f64)) -> PathCommand {
    const KAPPA: f64 = 0.552_284_749_830_793_6;
    let tangent = |(x, y): (f64, f64)| (x + KAPPA * (corner.0 - x), y + KAPPA * (corner.1 - y));
    let (c1x, c1y) = tangent(from);
    let (c2x, c2y) = tangent(to);
    PathCommand::CurveTo(c1x, c1y, c2x, c2y, to.0, to.1)
}

/// 글상자에 공백이 아닌 실제 텍스트가 한 글자라도 있는지.
/// 그림을 원래 크기로 상자 안 한 자리에 놓는 채우기 모드.
fn is_placement_fill_mode(mode: crate::model::style::ImageFillMode) -> bool {
    use crate::model::style::ImageFillMode as M;
    matches!(
        mode,
        M::Center
            | M::CenterTop
            | M::CenterBottom
            | M::LeftCenter
            | M::LeftTop
            | M::LeftBottom
            | M::RightCenter
            | M::RightTop
            | M::RightBottom
    )
}

/// 연결된 글상자로 넘어간 첫 문단의 위치. 넘침 문단은 첫 글상자의 문단 리스트에 함께
/// 저장되지만 다음 상자의 너비(`segment_width`)로 조판되고 줄 위끝을 그 상자 위에서
/// 다시 시작한다. 같은 상자 안의 저장 줄 위끝은 뒤로 가지 않으므로, 너비가 다르면서
/// 앞 줄들의 위끝 이하로 되돌아간 줄만 넘침의 시작이다. 줄간격 때문에 앞 줄 상자의
/// 아래끝보다 위에서 시작하는(겹친) 줄은 같은 상자의 다음 줄이다.
fn textbox_linked_overflow_start(paragraphs: &[Paragraph]) -> Option<usize> {
    let first_sw = paragraphs
        .first()
        .and_then(|p| p.line_segs.first())
        .map(|ls| ls.segment_width)?;
    let mut max_line_top: Option<i32> = None;
    for (pi, para) in paragraphs.iter().enumerate() {
        let Some(first_ls) = para.line_segs.first() else {
            continue;
        };
        if pi > 0
            && first_ls.segment_width != first_sw
            && max_line_top.is_some_and(|top| first_ls.vertical_pos <= top)
        {
            return Some(pi);
        }
        for ls in &para.line_segs {
            max_line_top =
                Some(max_line_top.map_or(ls.vertical_pos, |top| top.max(ls.vertical_pos)));
        }
    }
    None
}

/// 표를 담은 글상자가 내용에 맞춰 늘어난 저장 높이(HU).
///
/// 한/글은 자리차지 표와 그 뒤 글줄이 글상자를 넘으면 상자를 늘려 그리고, 늘어난 높이를 개체의
/// 현재 크기에 저장한다. 개체 공통 높이는 늘리기 전 값이다. 마지막 저장 줄의 아래끝에 위아래 안
/// 여백을 더한 값이 현재 크기와 같을 때만 그 높이를 쓴다(고용센터 보고서 266쪽: 53241 + 1100 +
/// 566 = 54907, 공통 높이 43207).
fn stored_grown_textbox_height_hu(
    drawing: &crate::model::shape::DrawingObjAttr,
    text_box: &TextBox,
    paragraphs: &[Paragraph],
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    let holds_table = paragraphs.iter().any(|para| {
        para.controls.iter().any(|control| {
            matches!(control, Control::Table(table) if textbox_topbottom_table_shape(table))
        })
    });
    if !holds_table
        || paragraphs.iter().any(|para| {
            para.stored_text_partition_is_dirty()
                || para.cell_format_vpos_dirty
                || para
                    .line_segs
                    .iter()
                    .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        })
    {
        return None;
    }
    let last = paragraphs.last()?.line_segs.last()?;
    let height = last
        .vertical_pos
        .checked_add(last.line_height)?
        .checked_add(i32::from(text_box.margin_top))?
        .checked_add(i32::from(text_box.margin_bottom))?;
    let current = i32::try_from(drawing.shape_attr.current_height).ok()?;
    (height.abs_diff(current) <= 1).then_some(current)
}

fn textbox_contains_non_tac_picture(text_box: &TextBox) -> bool {
    text_box.paragraphs.iter().any(|para| {
        para.controls
            .iter()
            .any(|control| matches!(control, Control::Picture(pic) if !pic.common.treat_as_char))
    })
}

/// 종이를 세로 기준으로 쓰는 자식 도형은 글상자 밖에서 그린다.
/// 글상자 안의 텍스트를 정렬할 때도 같은 좌표계 소유를 사용한다.
fn textbox_child_uses_paper_origin(common: &CommonObjAttr) -> bool {
    !common.treat_as_char && common.vert_rel_to == VertRelTo::Paper
}

/// 글상자의 저장 줄에 놓인 제한 묶음은 본문처럼 앵커 문단의 위끝을 따른다.
/// 내용 높이와 실제 묶음 배치가 같은 유효 오프셋을 사용한다.
fn textbox_child_shape_vertical_offset_hu(shape: &ShapeObject, para: &Paragraph) -> i32 {
    if matches!(shape, ShapeObject::Group(_)) && !para.line_segs.is_empty() {
        crate::renderer::float_placement::body_para_topbottom_vertical_offset_hu(shape.common())
    } else {
        shape.common().vertical_offset as i32
    }
}

/// 글상자 안에서 문단 첫 줄을 밀 수 있는 자리차지 그림.
fn textbox_picture_pushes_first_line(common: &CommonObjAttr) -> bool {
    !common.treat_as_char
        && common.text_wrap == TextWrap::TopAndBottom
        && common.vert_rel_to == VertRelTo::Para
        && matches!(common.vert_align, VertAlign::Top | VertAlign::Inside)
}

/// 같은 문단의 자리차지 그림은 가장 아래에 닿는 그림까지 한 번만 줄을 민다.
/// 저장 첫 줄이 그 경계와 정확히 일치할 때만 모든 그림의 문단 위끝을 복원한다.
fn textbox_picture_band_lift_hu(paragraphs: &[Paragraph], index: usize) -> i32 {
    let bottom = paragraphs[index]
        .controls
        .iter()
        .filter_map(|control| {
            let Control::Picture(pic) = control else {
                return None;
            };
            let common = &pic.common;
            if !textbox_picture_pushes_first_line(common) {
                return None;
            }
            let offset =
                crate::renderer::float_placement::body_para_topbottom_vertical_offset_hu(common);
            Some(
                i64::from(offset)
                    + i64::from(common.margin.top)
                    + i64::from(common.height)
                    + i64::from(common.margin.bottom),
            )
        })
        .max();
    let Some(bottom) = bottom else { return 0 };
    let lift = textbox_first_line_push_hu(paragraphs, index);
    if lift > 0 && i64::from(lift) == bottom {
        lift
    } else {
        0
    }
}

/// 세로 정렬의 내용 높이와 실제 그림 배치가 같은 문단 원점을 사용한다.
fn textbox_floating_picture_offset_hu(common: &CommonObjAttr, band_lift: i32) -> i32 {
    use crate::renderer::float_placement::{
        body_para_topbottom_vertical_offset_hu, para_overlay_vertical_offset_hu,
    };
    if common.text_wrap != TextWrap::TopAndBottom {
        return para_overlay_vertical_offset_hu(common);
    }
    let offset = body_para_topbottom_vertical_offset_hu(common);
    if textbox_picture_pushes_first_line(common) {
        offset.saturating_sub(band_lift)
    } else {
        offset
    }
}

/// 저장 첫 줄이 문단 위끝에서 밀린 거리. 첫 문단의 위끝은 글상자 글 영역의 위끝(0)이다.
fn textbox_first_line_push_hu(paragraphs: &[Paragraph], index: usize) -> i32 {
    if index > 0 {
        return textbox_stored_anchor_lift_hu(paragraphs, index);
    }
    paragraphs
        .first()
        .filter(|para| {
            !para.stored_text_partition_is_dirty()
                && para.line_segs.iter().all(|line| {
                    line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                })
        })
        .and_then(|para| para.line_segs.first())
        .map_or(0, |line| line.vertical_pos.max(0))
}

fn textbox_vpos_origin_hu(common: &CommonObjAttr, matrix_positioned: bool) -> Option<i32> {
    if matrix_positioned || common.treat_as_char {
        return None;
    }
    if !matches!(common.vert_rel_to, VertRelTo::Paper | VertRelTo::Page)
        || !matches!(common.vert_align, VertAlign::Top | VertAlign::Inside)
    {
        return None;
    }

    let origin = crate::renderer::float_placement::signed_hwpunit(common.vertical_offset);
    // 쪽 오프셋이 상자 자체 높이 안에 있으면 저장 줄 vpos를 쪽 좌표로 단정할 수 없다.
    // 이 경우 첫 줄의 상자 내부 여백을 보존한다. 쪽 좌표가 분명한 오프셋만 재기저화한다.
    (origin > 0 && origin >= common.height as i32).then_some(origin)
}

fn normalize_textbox_vpos_hu(vertical_pos: i32, origin_hu: Option<i32>) -> i32 {
    match origin_hu {
        Some(origin) if origin > 0 && vertical_pos >= origin => vertical_pos - origin,
        _ => vertical_pos,
    }
}

/// 글상자의 모든 저장 줄이 종이 좌표로 적혔으면 상자의 종이 가로 자리를 준다.
/// 세로 자리가 상자의 종이 세로 자리 아래이고 가로 시작도 상자의 종이 왼쪽 오른편인 줄만 종이
/// 좌표다. 한 줄이라도 상자 기준이면 섞어 읽지 않는다.
fn textbox_paper_line_origin_x(
    paragraphs: &[Paragraph],
    origin_y_hu: Option<i32>,
    box_x_hu: i32,
) -> Option<i32> {
    let origin_y = origin_y_hu.filter(|origin| *origin > 0)?;
    if box_x_hu <= 0 {
        return None;
    }
    // px 왕복에서 생기는 1HU 차이는 같은 자리다.
    let mut lines = paragraphs
        .iter()
        .flat_map(|para| &para.line_segs)
        .peekable();
    lines.peek()?;
    lines
        .all(|line| line.vertical_pos >= origin_y && line.column_start + 1 >= box_x_hu)
        .then_some(box_x_hu)
}

fn textbox_vpos_px(vertical_pos: i32, origin_hu: Option<i32>, dpi: f64) -> f64 {
    hwpunit_to_px(normalize_textbox_vpos_hu(vertical_pos, origin_hu), dpi)
}

/// 글상자 안 글 앞·뒤 표와 저장된 어울림 표의 (가로, 세로) 오프셋(px).
/// 가로 단·문단 기준 왼쪽 정렬, 세로 문단 기준만 다룬다. 그 밖의 배치는 None 이며 기존처럼 문단 정렬로 놓는다.
fn textbox_floating_table_offset_px(
    common: &CommonObjAttr,
    outer_margin_left: i16,
    outer_margin_top: i16,
    unstored: bool,
    dpi: f64,
) -> Option<(f64, f64)> {
    let floating =
        matches!(
            common.text_wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText
        ) || (!unstored && common.flow_with_text && common.text_wrap == TextWrap::Square);
    let horz = matches!(common.horz_rel_to, HorzRelTo::Column | HorzRelTo::Para)
        && common.horz_align == HorzAlign::Left;
    let vert = common.vert_rel_to == VertRelTo::Para && common.vert_align == VertAlign::Top;
    (!common.treat_as_char && floating && horz && vert).then(|| {
        // 저장 줄 없는 자유 배치 표는 정렬할 글 흐름·바깥 여백을 소유하지 않는다.
        let free = unstored && !common.flow_with_text;
        let margin_left = if free {
            0.0
        } else {
            f64::from(outer_margin_left)
        };
        let margin_top = if free {
            0.0
        } else {
            f64::from(outer_margin_top)
        };
        (
            // 부호 있는 저장 오프셋과 여백은 합계가 i32 범위를 넘을 수 있다.
            // f64는 이 정수 범위를 정확히 표현하므로 좌표를 자르거나 감싸지 않는다.
            (common.horizontal_offset as i32 as f64 + margin_left) * dpi / HWPUNIT_PER_INCH,
            (if unstored && common.flow_with_text {
                // 글상자 안 영역 제한은 음수 문단 오프셋을 내용 위끝에서 제한한다.
                f64::from((common.vertical_offset as i32).max(0))
            } else {
                common.vertical_offset as i32 as f64
            } + margin_top)
                * dpi
                / HWPUNIT_PER_INCH,
        )
    })
}

/// [PK-40987] 저장 줄 없는 글상자 문단에 놓인 문단 기준 자리차지(위아래) 표의 띠.
///
/// 한컴(웹한글기안기 인쇄·화면 실측)은 이 표를 `문단 위끝 + 세로 오프셋 + 바깥 위 여백` 에 놓고, 다음
/// 문단을 `표 바닥 + 바깥 아래 여백` 에서 시작한다. 빈 앵커 문단의 자기 줄은 그 띠에 흡수되고,
/// 글 있는 앵커 문단은 띠에 걸리는 줄만 띠 아래로 간다(띠 위의 줄은 제자리).
/// 가로·세로 정렬은 단·문단 기준 왼쪽, 문단 기준 위만 다룬다. 앵커 문단의 컨트롤은 이런 표뿐이어야 한다.
/// 돌려주는 값은 문단 위끝 기준 (가로 오프셋, 표 위 오프셋, 띠 아래끝) px 이며, 해당하지 않으면 `None` 이다.
fn textbox_topbottom_table_band_px(
    para: &Paragraph,
    table: &crate::model::table::Table,
    dpi: f64,
) -> Option<(f64, f64, f64)> {
    let common = &table.common;
    if !textbox_topbottom_table_shape(table)
        || !crate::renderer::para_has_no_stored_line_segs(para)
        || !para.controls.iter().all(|control| match control {
            Control::Table(other) => textbox_topbottom_table_shape(other),
            _ => false,
        })
    {
        return None;
    }
    let px = |hu: f64| hu * dpi / HWPUNIT_PER_INCH;
    let top = common.vertical_offset as i32 as f64 + f64::from(table.outer_margin_top);
    let bottom = top + f64::from(common.height) + f64::from(table.outer_margin_bottom);
    Some((
        px(common.horizontal_offset as i32 as f64 + f64::from(table.outer_margin_left)),
        px(top),
        px(bottom),
    ))
}

/// [PK-40987] 띠 계약이 다루는 표 형상(글자처럼 아님, 자리차지, 문단 기준 위, 단·문단 기준 왼쪽).
fn textbox_topbottom_table_shape(table: &crate::model::table::Table) -> bool {
    let common = &table.common;
    !common.treat_as_char
        && common.text_wrap == TextWrap::TopAndBottom
        && common.vert_rel_to == VertRelTo::Para
        && common.vert_align == VertAlign::Top
        && matches!(common.horz_rel_to, HorzRelTo::Column | HorzRelTo::Para)
        && common.horz_align == HorzAlign::Left
}

/// [PK-40987] 문단이 가진 띠 표들의 (가장 위 표 위, 가장 아래 띠 끝)(문단 위끝 기준 px).
fn textbox_topbottom_table_band_extent_px(para: &Paragraph, dpi: f64) -> Option<(f64, f64)> {
    para.controls
        .iter()
        .filter_map(|control| match control {
            Control::Table(table) => textbox_topbottom_table_band_px(para, table, dpi),
            _ => None,
        })
        .map(|(_, top, bottom)| (top, bottom))
        .reduce(|(t0, b0), (t1, b1)| (t0.min(t1), b0.max(b1)))
}

/// [PK-40987] 저장 줄 있는 글상자의 세로 정렬 높이에 드는 비글자처럼 표의 바닥(문단 저장 vpos 기준 HU).
/// 문단 기준 위 정렬에서 세로 오프셋과 표의 바깥 높이를 합한다.
fn textbox_stored_table_bottom_hu(table: &crate::model::table::Table) -> Option<i32> {
    let common = &table.common;
    (!common.treat_as_char
        && (matches!(
            common.text_wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText | TextWrap::TopAndBottom
        ) || (common.flow_with_text && common.text_wrap == TextWrap::Square))
        && common.vert_rel_to == VertRelTo::Para
        && common.vert_align == VertAlign::Top)
        .then(|| {
            (common.vertical_offset as i32)
                .saturating_add(i32::from(table.outer_margin_top))
                .saturating_add(common.height as i32)
                .saturating_add(i32::from(table.outer_margin_bottom))
        })
}

/// [PK-40987] 저장 줄 있는 글상자 문단의 앵커 위끝이 첫 저장 줄보다 위에 있는 양(HU, 0 이상).
///
/// 한컴은 자리차지 표 띠가 앵커 문단의 줄을 밀면 그 줄을 띠 아래에 저장한다(실문서: 앞 문단 끝
/// 44967 + 오프셋 164 + 바깥 위 283 + 높이 11650 + 바깥 아래 283 = 앵커 줄 57347). 표 자리와 내용
/// 높이는 줄이 아니라 앞 문단 끝(앞 문단 마지막 줄 vpos + 줄 높이 + 줄 간격)을 문단 위끝으로 쓴다.
/// 앞 문단이 없거나 줄이 밀리지 않았으면 0 이다.
///
/// 앞 문단 아래 간격(`previous_after_hu`)은 문단 위끝보다 위에 있다. 띠가 줄을 밀지 않은 앵커도
/// 두 문단 사이 간격만큼 줄이 내려가 있으므로 그 간격까지 표를 끌어올리지 않는다(고용센터 보고서
/// 266쪽: 앵커 줄 25844 = 앞 문단 끝 24844 + 앞 문단 아래 500 + 문단 위 500, 표 띠의 위끝 25344).
fn textbox_stored_table_anchor_lift_hu(
    paragraphs: &[Paragraph],
    index: usize,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> i32 {
    let previous_after_hu = index
        .checked_sub(1)
        .and_then(|prev| {
            styles
                .para_styles
                .get(paragraphs.get(prev)?.para_shape_id as usize)
        })
        .map_or(0, |style| px_to_hwpunit(style.spacing_after.max(0.0), dpi));
    textbox_stored_anchor_lift_hu(paragraphs, index)
        .saturating_sub(previous_after_hu)
        .max(0)
}

/// 앵커 줄과 앞 문단 끝 사이의 저장 거리(HU, 0 이상). 문단 간격도 들어 있다.
fn textbox_stored_anchor_lift_hu(paragraphs: &[Paragraph], index: usize) -> i32 {
    let Some(own) = paragraphs
        .get(index)
        .and_then(|para| para.line_segs.first())
        .map(|line| line.vertical_pos)
    else {
        return 0;
    };
    let Some(previous_end) = index
        .checked_sub(1)
        .and_then(|prev| paragraphs.get(prev))
        .and_then(|para| para.line_segs.last())
        .map(|line| {
            line.vertical_pos
                .saturating_add(line.line_height)
                .saturating_add(line.line_spacing)
        })
    else {
        return 0;
    };
    own.saturating_sub(previous_end).max(0)
}

/// [PK-40987] 저장 줄 있는 글상자 문단의 자리차지 표 자리(가로·세로 오프셋 + 바깥 여백, px).
/// 저장 줄이 뒤 흐름을 이미 담으므로 표 자리만 글 앞으로 표와 같은 오프셋에 놓는다. 띠가 앵커 줄을
/// 민 문단은 앞 문단 끝을 문단 위끝으로 쓴다(`anchor_lift_hu`).
fn textbox_stored_topbottom_table_offset_px(
    para: &Paragraph,
    table: &crate::model::table::Table,
    anchor_lift_hu: i32,
    dpi: f64,
) -> Option<(f64, f64)> {
    let common = &table.common;
    (textbox_topbottom_table_shape(table) && !crate::renderer::para_has_no_stored_line_segs(para))
        .then(|| {
            (
                (common.horizontal_offset as i32 as f64 + f64::from(table.outer_margin_left)) * dpi
                    / HWPUNIT_PER_INCH,
                (common.vertical_offset as i32 as f64 + f64::from(table.outer_margin_top)
                    - f64::from(anchor_lift_hu))
                    * dpi
                    / HWPUNIT_PER_INCH,
            )
        })
}

fn push_placeholder_render_node(
    tree: &mut PageLayoutContext,
    parent: &mut RenderNode,
    bbox: BoundingBox,
    fill_color: u32,
    stroke_color: u32,
    label: String,
) {
    let node_id = tree.next_id();
    let node = RenderNode::new(
        node_id,
        RenderNodeType::Placeholder(crate::renderer::render_tree::PlaceholderNode::new(
            fill_color,
            stroke_color,
            label,
        )),
        bbox,
    );
    parent.children.push(node);
}

/// OLE와 묶음의 편집 주소에 셀 경로를 포함한다. 본문 직속 개체에는 경로가 없다.
fn control_cell_context(
    parent_cell_path: &[CellPathEntry],
    para_index: usize,
) -> Option<crate::renderer::layout::CellContext> {
    (!parent_cell_path.is_empty()).then(|| crate::renderer::layout::CellContext {
        in_textbox: false,
        parent_para_index: para_index,
        path: parent_cell_path.to_vec(),
    })
}

fn push_ole_placeholder_render_node(
    tree: &mut PageLayoutContext,
    parent: &mut RenderNode,
    bbox: BoundingBox,
    fill_color: u32,
    stroke_color: u32,
    label: String,
    section_index: usize,
    para_index: usize,
    control_index: usize,
    parent_cell_path: &[CellPathEntry],
) {
    let node_id = tree.next_id();
    let node = RenderNode::new(
        node_id,
        RenderNodeType::Placeholder(crate::renderer::render_tree::PlaceholderNode::ole(
            fill_color,
            stroke_color,
            label,
            section_index,
            para_index,
            control_index,
            control_cell_context(parent_cell_path, para_index),
        )),
        bbox,
    );
    parent.children.push(node);
}

fn push_raw_svg_render_node(
    tree: &mut PageLayoutContext,
    parent: &mut RenderNode,
    bbox: BoundingBox,
    svg: String,
) {
    let node_id = tree.next_id();
    let node = RenderNode::new(
        node_id,
        RenderNodeType::RawSvg(crate::renderer::render_tree::RawSvgNode::new(svg)),
        bbox,
    );
    parent.children.push(node);
}

fn push_ole_raw_svg_render_node(
    tree: &mut PageLayoutContext,
    parent: &mut RenderNode,
    bbox: BoundingBox,
    svg: String,
    section_index: usize,
    para_index: usize,
    control_index: usize,
    parent_cell_path: &[CellPathEntry],
) {
    let node_id = tree.next_id();
    let node = RenderNode::new(
        node_id,
        RenderNodeType::RawSvg(crate::renderer::render_tree::RawSvgNode::ole(
            svg,
            section_index,
            para_index,
            control_index,
            control_cell_context(parent_cell_path, para_index),
        )),
        bbox,
    );
    parent.children.push(node);
}

fn push_ole_empty_para_end_anchor(
    tree: &mut PageLayoutContext,
    parent: &mut RenderNode,
    anchor_x: f64,
    anchor_y: f64,
    para: &Paragraph,
    section_index: usize,
    para_index: usize,
    styles: &ResolvedStyleSet,
) {
    let char_shape_id = para.char_shape_id_at(0).unwrap_or(0);
    let style = resolved_to_text_style(styles, char_shape_id, 0);
    let line_height = para
        .line_segs
        .first()
        .map(|line| hwpunit_to_px(line.line_height, crate::renderer::DEFAULT_DPI))
        .filter(|height| *height > 0.0)
        .unwrap_or_else(|| (style.font_size * 1.2).max(12.0));
    let baseline = para
        .line_segs
        .first()
        .map(|line| hwpunit_to_px(line.baseline_distance, crate::renderer::DEFAULT_DPI))
        .filter(|baseline| *baseline > 0.0)
        .unwrap_or(style.font_size * 0.85);

    let node = RenderNode::new(
        tree.next_id(),
        RenderNodeType::TextRun(TextRunNode {
            text: String::new(),
            style,
            char_shape_id: Some(char_shape_id),
            para_shape_id: Some(para.para_shape_id),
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
        BoundingBox::new(anchor_x, anchor_y, 0.0, line_height),
    );
    parent.children.push(node);
}

fn ole_chart_fallback_label(message: impl AsRef<str>, bin_data_id: u32) -> String {
    format!("{} (BinData #{bin_data_id})", message.as_ref())
}

fn measure_composed_text_range_width(
    composed: &ComposedParagraph,
    styles: &ResolvedStyleSet,
    start: usize,
    end: usize,
) -> f64 {
    match measure_composed_text_range_width_with_storage(
        composed,
        styles,
        start,
        end,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn measure_composed_text_range_width_with_storage<S: crate::storage::Storage>(
    composed: &ComposedParagraph,
    styles: &ResolvedStyleSet,
    start: usize,
    end: usize,
    storage: &S,
) -> Result<f64, S::Error> {
    Ok({
        if start >= end {
            return Ok(0.0);
        }

        let tab_width = styles
            .para_styles
            .get(composed.para_style_id as usize)
            .map(|s| styles.default_tab_width(s.default_tab_width))
            .unwrap_or(0.0);
        let mut width = 0.0;

        for line in &composed.lines {
            let mut run_start = line.char_start;
            for run in &line.runs {
                let run_len = run.text.chars().count();
                let run_end = run_start + run_len;
                let seg_start = start.max(run_start);
                let seg_end = end.min(run_end);

                if seg_start < seg_end {
                    let seg_text = storage.chars(
                        run.text
                            .chars()
                            .skip(seg_start - run_start)
                            .take(seg_end - seg_start),
                    )?;
                    let mut style = run.try_text_style(styles, storage)?;
                    style.default_tab_width = tab_width;
                    width += super::text_measurement::estimate_text_width_with_storage(
                        &seg_text, &style, storage,
                    )?;
                }

                run_start = run_end;
            }
        }

        width
    })
}

/// 글자처럼 취급하는 개체가 줄에서 차지하는 자리(바깥 여백 포함).
fn inline_object_slot_px(common: &crate::model::shape::CommonObjAttr, dpi: f64) -> (f64, f64) {
    let margin = &common.margin;
    (
        hwpunit_to_px(
            common.width as i32 + margin.left as i32 + margin.right as i32,
            dpi,
        ),
        hwpunit_to_px(
            common.height as i32 + margin.top as i32 + margin.bottom as i32,
            dpi,
        ),
    )
}

fn matrix_textbox_lines_need_reflow(para: &Paragraph) -> bool {
    para.controls.is_empty()
        && !para.text.is_empty()
        && !para.text.contains('\n')
        && para.line_segs.len() > 1
}

/// [#9076] 글자 없는 문단의 저장 줄이 미기입 누름틀 안내문을 넣고 나눈 사다리이고, 그 문단에
/// 글자처럼 취급 개체가 있는가.
///
/// 한/글은 안내문을 문단 글자로 저장하고 인쇄에서는 안내문 없이 줄을 다시 나눈다(#9005).
/// 안내문만 있던 줄이 사라지고 개체가 앞 줄로 올라오므로 저장 줄로는 개체의 줄을 정할 수 없다.
/// 개체 줄은 높이가 개체에서 나와, 다시 나눈 사다리가 안내문 없는 한/글 저장값과 같다.
/// 글자가 있는 문단은 다시 나누면 한/글의 글자 줄 높이를 잃으므로 저장 줄을 그대로 쓴다.
fn hidden_guide_object_rows_need_reflow(para: &Paragraph) -> bool {
    para.text.is_empty()
        && para.stored_rows_include_hidden_guide()
        && para.controls.iter().any(Control::is_treat_as_char_object)
}

/// A content-grown, unprotected inline textbox may retain a wrapped cache after
/// its full text fits the unchanged width. Project both its text and host frame
/// together; a paint-only collapse would leave the old height in pagination.
pub(crate) fn normalized_single_line_inline_textbox_host(
    host: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<Paragraph> {
    match normalized_single_line_inline_textbox_host_with_storage(
        host,
        styles,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn normalized_single_line_inline_textbox_host_with_storage<
    S: crate::storage::Storage,
>(
    host: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<Option<Paragraph>, S::Error> {
    crate::storage::with_optional(|failure| {
        let [host_line] = host.line_segs.as_slice() else {
            return None;
        };
        let [Control::Shape(shape)] = host.controls.as_slice() else {
            return None;
        };
        let common = shape.common();
        let attr = shape.shape_attr();
        let drawing = shape.drawing()?;
        let text_box = drawing.text_box.as_ref()?;
        let [paragraph] = text_box.paragraphs.as_slice() else {
            return None;
        };
        let first = paragraph.line_segs.first()?;
        let last = paragraph.line_segs.last()?;
        if !host.text.is_empty()
            || host.stored_text_partition_is_dirty()
            || host.cell_format_vpos_dirty
            || host_line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || !common.treat_as_char
            || common.size_protect
            || drawing.caption.is_some()
            || common.height == 0
            || common.height > i32::MAX as u32
            || common.width == 0
            || common.width > i32::MAX as u32
            || attr.group_level != 0
            || attr.rotation_angle != 0
            || attr.render_b.abs() > 1e-6
            || attr.render_c.abs() > 1e-6
            || attr.render_ty.abs() > 1e-6
            || (attr.render_sx - 1.0).abs() > 1e-6
            || attr.original_width != common.width
            || attr.current_width != common.width
            || attr.original_height != common.height
            || attr.current_height <= common.height
            || attr.current_height > i32::MAX as u32
            || (attr.render_sy - f64::from(attr.current_height) / f64::from(attr.original_height))
                .abs()
                > 1e-6
            || host_line.line_height != shape.flow_height_hu()
            || host_line.segment_width <= 0
            || text_box.list_attr & 0x07 != 0
            || text_box.raw_list_header_extra.iter().any(|&byte| byte != 0)
            || [
                text_box.margin_left,
                text_box.margin_right,
                text_box.margin_top,
                text_box.margin_bottom,
            ]
            .iter()
            .any(|&margin| margin < 0)
            || !matrix_textbox_lines_need_reflow(paragraph)
            || paragraph.text.contains(['\r', '\t'])
            || paragraph.stored_text_partition_is_dirty()
            || first.vertical_pos != 0
            || first.text_start != 0
            || paragraph.line_segs.iter().any(|line| {
                line.line_height <= 0
                    || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            })
            || paragraph.line_seg_text_start(paragraph.line_segs.len() - 1)
                >= paragraph.char_offsets.last().copied()?.saturating_add(1)
        {
            return None;
        }
        let padding = i32::from(text_box.margin_top) + i32::from(text_box.margin_bottom);
        let cached_height = last
            .vertical_pos
            .checked_add(last.line_height)?
            .checked_add(padding)?;
        if cached_height != attr.current_height as i32 {
            return None;
        }
        let para_style = styles.para_styles.get(paragraph.para_shape_id as usize)?;
        let inner_width = hwpunit_to_px(
            common.width as i32
                - i32::from(text_box.margin_left)
                - i32::from(text_box.margin_right),
            dpi,
        ) - para_style.margin_left
            - para_style.margin_right
            - para_style.indent.max(0.0);
        let composed = crate::storage::optional(
            crate::renderer::composer::compose_paragraph_in_context_with_storage(
                paragraph, styles, storage,
            ),
            failure,
        )?;
        let width = crate::storage::optional(
            measure_composed_text_range_width_with_storage(
                &composed,
                styles,
                0,
                paragraph.text.chars().count(),
                storage,
            ),
            failure,
        )?;
        let height = first
            .line_height
            .checked_add(padding)?
            .max(common.height as i32);
        if inner_width <= 0.0
            || !width.is_finite()
            || width > inner_width
            || height >= attr.current_height as i32
        {
            return None;
        }
        let mut projected = crate::storage::optional(storage.clone_paragraph(host), failure)?;
        let Control::Shape(shape) = &mut projected.controls[0] else {
            return None;
        };
        let mut single_line =
            crate::storage::optional(crate::storage::try_clone(first, storage), failure)?;
        single_line.segment_width = px_to_hwpunit(inner_width, dpi);
        single_line.tag |= crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
        shape.drawing_mut()?.text_box.as_mut()?.paragraphs[0].replace_line_segs(
            crate::storage::optional(storage.collect([single_line]), failure)?,
        );
        let attr = shape.shape_attr_mut();
        attr.current_height = height as u32;
        attr.render_sy = f64::from(height) / f64::from(attr.original_height);
        attr.rotation_center.y = height / 2;
        crate::storage::optional(
            crate::renderer::composer::try_reflow_line_segs(
                &mut projected,
                ParagraphBox::content_width_px(hwpunit_to_px(host_line.segment_width, dpi), dpi),
                styles,
                dpi,
                storage,
            ),
            failure,
        )?;
        for line in &mut projected.line_segs {
            line.tag |= crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
        }
        Some(projected)
    })
}

/// The fresh lines of an unprotected inline textbox own its flow height as
/// well as its paint bounds. Project the grown frame without changing the
/// source document's size or its absent stored lines.
pub(crate) fn normalized_multiline_inline_textbox_host_with_storage<S: crate::storage::Storage>(
    host: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
    geometry: crate::model::provenance::StoredGeometryPolicy,
    storage: &S,
) -> Result<Option<Paragraph>, S::Error> {
    use crate::model::paragraph::LineSeg;
    use crate::model::shape::SizeCriterion;

    let [host_line] = host.line_segs.as_slice() else {
        return Ok(None);
    };
    if host_line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 || host_line.segment_width <= 0 {
        return Ok(None);
    }
    let mut grown = storage.vec(0)?;
    for (index, control) in host.controls.iter().enumerate() {
        let Control::Shape(shape) = control else {
            continue;
        };
        let ShapeObject::Rectangle(rect) = shape.as_ref() else {
            continue;
        };
        let common = &rect.common;
        let attr = &rect.drawing.shape_attr;
        let Some(text_box) = rect.drawing.text_box.as_ref() else {
            continue;
        };
        let [paragraph] = text_box.paragraphs.as_slice() else {
            continue;
        };
        if !common.treat_as_char
            || common.size_protect
            || common.width_criterion != SizeCriterion::Absolute
            || common.height_criterion != SizeCriterion::Absolute
            || common.width == 0
            || common.height == 0
            || common.width > i32::MAX as u32
            || common.height > i32::MAX as u32
            || attr.group_level != 0
            || attr.rotation_angle != 0
            || attr.horz_flip
            || attr.vert_flip
            || attr.render_b != 0.0
            || attr.render_c != 0.0
            || attr.render_sx != 1.0
            || attr.render_sy != 1.0
            || attr.original_width != common.width
            || attr.current_width != common.width
            || attr.original_height != common.height
            || attr.current_height != common.height
            || attr.current_height_was_zero
            || rect.drawing.caption.is_some()
            || text_box.list_attr & 0x07 != 0
            || text_box.paint_clip.is_some()
            || paragraph.text.is_empty()
            || !paragraph.line_segs.is_empty()
            || !paragraph.controls.is_empty()
            || [
                text_box.margin_left,
                text_box.margin_right,
                text_box.margin_top,
                text_box.margin_bottom,
            ]
            .iter()
            .any(|&margin| margin < 0)
        {
            continue;
        }
        let width = crate::renderer::composer::cell_inner_text_width(
            hwpunit_to_px(common.width as i32, dpi),
            hwpunit_to_px(i32::from(text_box.margin_left), dpi),
            hwpunit_to_px(i32::from(text_box.margin_right), dpi),
            dpi,
        );
        let composed = crate::renderer::composer::compose_paragraph_in_context_with_storage(
            paragraph, styles, storage,
        )?;
        let style = styles.para_styles.get(composed.para_style_id as usize);
        let inner_width = style.map_or(width, |style| {
            width - style.margin_left - style.margin_right
        });
        if inner_width <= 0.0 {
            continue;
        }
        let Some(composed) =
            crate::renderer::composer::recompose_stored_lines_in_frame_with_storage(
                &composed,
                paragraph,
                ParagraphBox::body_for_style(width, style, dpi),
                inner_width,
                styles,
                dpi,
                geometry,
                crate::renderer::composer::StoredRowMissPolicy::Reflow,
                &[],
                storage,
            )?
        else {
            continue;
        };
        let Some((last, preceding)) = composed.lines.split_last() else {
            continue;
        };
        if preceding.is_empty() {
            continue;
        }
        let height = preceding
            .iter()
            .fold(last.line_height, |height, line| {
                height
                    .saturating_add(line.line_height)
                    .saturating_add(line.line_spacing)
            })
            .saturating_add(i32::from(text_box.margin_top))
            .saturating_add(i32::from(text_box.margin_bottom));
        if height > common.height as i32 {
            storage.push(&mut grown, (index, height as u32))?;
        }
    }
    if grown.is_empty() {
        return Ok(None);
    }
    let mut projected = storage.clone_paragraph(host)?;
    for (index, height) in grown {
        let Control::Shape(shape) = &mut projected.controls[index] else {
            continue;
        };
        shape.common_mut().height = height;
        let attr = shape.shape_attr_mut();
        attr.current_height = height;
        attr.render_sy = f64::from(height) / f64::from(attr.original_height);
        attr.rotation_center.y = height as i32 / 2;
    }
    crate::renderer::composer::try_reflow_line_segs(
        &mut projected,
        ParagraphBox::content_width_px(hwpunit_to_px(host_line.segment_width, dpi), dpi),
        styles,
        dpi,
        storage,
    )?;
    // The common frame projection moves following paragraphs by the change
    // of the one source row; a changed partition must keep its existing path.
    if projected.line_segs.len() != 1 {
        return Ok(None);
    }
    projected.line_segs[0].tag |= LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    Ok(Some(projected))
}

fn matrix_textbox_lines_overflow_height(para: &Paragraph, available_height: f64, dpi: f64) -> bool {
    para.line_segs.last().is_some_and(|seg| {
        hwpunit_to_px(seg.vertical_pos.saturating_add(seg.line_height), dpi)
            > available_height + 0.5
    })
}

enum MatrixTextboxReflow {
    None,
    All,
    ExpandedGroup,
    WiderParagraphs,
    ForeignRows,
}

fn matrix_textbox_reflow(
    matrix_positioned: bool,
    drawing: &DrawingObjAttr,
    text_box: &TextBox,
    text_direction: u8,
    available_width: f64,
    available_height: f64,
    dpi: f64,
) -> MatrixTextboxReflow {
    if text_direction != 0
        || available_width <= 0.0
        || available_height <= 0.0
        || !matrix_positioned
    {
        return MatrixTextboxReflow::None;
    }

    let sa = &drawing.shape_attr;
    let has_axis_scale =
        (sa.render_sx.abs() - 1.0).abs() > 0.001 || (sa.render_sy.abs() - 1.0).abs() > 0.001;
    let has_rotation_or_shear = sa.render_b.abs() > 1e-6 || sa.render_c.abs() > 1e-6;
    if has_rotation_or_shear {
        return MatrixTextboxReflow::None;
    }
    if !has_axis_scale {
        // 늘이거나 줄이지 않은 묶음 글상자도 다음 어절이 들어가는 저장 줄은 다시 나눈다
        // (문서 #564 74·110·122쪽 장 제목: 남는 폭이 2.2px 뿐인 줄도 한/글은 다시 채운다).
        // curSz가 0인 바탕쪽 제목은 저장 줄이 우선이다(#5947).
        return if sa.group_level > 0 && !sa.current_width_was_zero && sa.current_width > 0 {
            MatrixTextboxReflow::ForeignRows
        } else {
            MatrixTextboxReflow::None
        };
    }
    // Y-only 축소(sy<1, sx≈1)는 저장 줄의 가로폭을 바꾸지 않는다. groupLevel>0 만으로
    // 재래핑하면 행정업무운영편람 바탕쪽 "업무관리시스템"처럼 저장 1글자×7줄이
    // 가용 폭(lastWidth 2374 HU) 기준 2글자 줄로 합쳐져 세로 제목이 깨진다.
    // 축소와 높이 초과는 기존처럼 글상자 전체에서 판단한다.
    let width_compressed_group_child =
        sa.group_level > 0 && sa.render_sx > 0.0 && sa.render_sx < 0.99;
    if width_compressed_group_child
        || text_box.paragraphs.iter().any(|para| {
            matrix_textbox_lines_need_reflow(para)
                && matrix_textbox_lines_overflow_height(para, available_height, dpi)
        })
    {
        return MatrixTextboxReflow::All;
    }
    if sa.group_level > 0 && sa.render_sx > 1.01 {
        return MatrixTextboxReflow::ExpandedGroup;
    }
    // 명시된 틀의 실제 문단 폭이 커진 경우만 해당 문단을 다시 나눈다.
    // curSz가 0인 바탕쪽 제목은 저장 줄이 우선이다(#5947).
    if sa.group_level > 0
        && !sa.current_width_was_zero
        && sa.current_width > 0
        && text_box.max_width == sa.current_width
    {
        MatrixTextboxReflow::WiderParagraphs
    } else {
        MatrixTextboxReflow::None
    }
}

/// 한/글 개체 속성의 기울이기만 저장한 독립 도형(회전·대칭 없음)의 쪽 공간 행렬과
/// 원래 크기(px). 저장 행렬은 원래 좌표를 개체 틀(외접 상자) 안으로 옮긴다.
/// 다각형은 꼭짓점에 저장 행렬을 직접 적용하므로 여기서 다시 기울이지 않는다.
fn skew_page_matrix(
    shape: &crate::model::shape::ShapeObject,
    x: f64,
    y: f64,
    dpi: f64,
) -> Option<([f64; 6], f64, f64)> {
    let [a, c, b, d, tx, ty] = crate::model::shape::shadow::frame_skew_hu(shape)?;
    let sa = shape.shape_attr();
    let unit = dpi / super::super::HWPUNIT_PER_INCH;
    Some((
        [
            a,
            c,
            b,
            d,
            x - a * x - b * y + tx * unit,
            y - c * x - d * y + ty * unit,
        ],
        f64::from(sa.original_width) * unit,
        f64::from(sa.original_height) * unit,
    ))
}

fn reflow_matrix_textbox_para(
    para: &mut Paragraph,
    available_width: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    if !matrix_textbox_lines_need_reflow(para) {
        return;
    }

    textbox_reflow::in_frame(para, available_width, styles, dpi);
}

impl LayoutEngine {
    fn push_hwpx_hmapsi_preview_clip_node(
        &self,
        tree: &mut PageLayoutContext,
        parent: &mut RenderNode,
        bbox: BoundingBox,
        cfb_data: &[u8],
        section_index: usize,
        para_index: usize,
        control_index: usize,
        parent_cell_path: &[CellPathEntry],
    ) -> bool {
        if !self.profile.get().hwpx_stored_layout()
            || !crate::parser::ole_container::is_hmapsi_ole_container(cfb_data)
        {
            return false;
        }
        // [#4277] 페이지 기하는 프레임에서 읽는다 — 페인트 root 를 거치지 않는다.
        if tree.page_index() != 0 {
            return false;
        }
        let (page_width, page_height) = tree.page_size();
        let preview = self.hwpx_page_preview.borrow();
        let Some(preview) = preview.as_ref() else {
            return false;
        };

        use base64::Engine;
        let node_id = tree.next_id();
        let clip_id = format!("hmapsi-preview-clip-{node_id}");
        let href = format!(
            "data:{};base64,{}",
            preview.mime,
            base64::engine::general_purpose::STANDARD.encode(&preview.data)
        );
        let svg = format!(
            "<defs><clipPath id=\"{}\" clipPathUnits=\"userSpaceOnUse\"><rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\"/></clipPath></defs>\
<image x=\"0\" y=\"0\" width=\"{:.2}\" height=\"{:.2}\" preserveAspectRatio=\"none\" clip-path=\"url(#{})\" xlink:href=\"{}\" href=\"{}\"/>",
            clip_id,
            bbox.x,
            bbox.y,
            bbox.width,
            bbox.height,
            page_width,
            page_height,
            clip_id,
            href,
            href
        );
        let node = RenderNode::new(
            node_id,
            // HMapsi preview도 다른 OLE preview와 동일하게 원본 control을 보존한다.
            // 화면에는 이미 그려졌지만 ref가 없으면 getPageControlLayout()이 이를 `ole`
            // 선택 대상으로 방출하지 않아 Studio 클릭이 텍스트 hit-test로 빠진다 (#3319).
            RenderNodeType::RawSvg(crate::renderer::render_tree::RawSvgNode::ole(
                svg,
                section_index,
                para_index,
                control_index,
                control_cell_context(parent_cell_path, para_index),
            )),
            bbox,
        );
        parent.children.push(node);
        true
    }

    pub(crate) fn scan_textbox_overflow(
        &self,
        paragraphs: &[Paragraph],
        shape_items: &[(i32, usize, usize, f64, Alignment)],
    ) -> std::collections::HashMap<(usize, usize), Vec<Paragraph>> {
        use crate::model::shape::ShapeObject;

        // 1단계: 오버플로우 문단 수집 (소스 텍스트박스에서)
        let mut overflow_paras: Vec<(i32, Vec<Paragraph>)> = Vec::new(); // (target_sw, paragraphs)
                                                                         // 빈 텍스트박스 수집 (타겟 후보)
        let mut empty_targets: Vec<(usize, usize, i32)> = Vec::new(); // (para_idx, ctrl_idx, inner_sw)

        for &(_, pi, ci, _, _) in shape_items {
            let para = match paragraphs.get(pi) {
                Some(p) => p,
                None => continue,
            };
            let ctrl = match para.controls.get(ci) {
                Some(c) => c,
                None => continue,
            };
            let drawing = match ctrl {
                Control::Shape(s) => match s.as_ref() {
                    ShapeObject::Rectangle(r) => &r.drawing,
                    _ => continue,
                },
                _ => continue,
            };
            let tb = match &drawing.text_box {
                Some(tb) => tb,
                None => continue,
            };

            // 텍스트가 있는 문단 수
            let has_text = tb.paragraphs.iter().any(|p| !p.text.is_empty());
            if !has_text {
                // 빈 텍스트박스: 첫 문단의 line_seg sw를 inner_sw로 사용하거나 계산
                // 실제로는 오버플로우 문단이 렌더링될 때 sw를 사용
                let inner_sw = tb
                    .paragraphs
                    .first()
                    .and_then(|p| p.line_segs.first())
                    .map(|ls| ls.segment_width)
                    .unwrap_or(0);
                empty_targets.push((pi, ci, inner_sw));
                continue;
            }

            if let Some(oi) = textbox_linked_overflow_start(&tb.paragraphs) {
                let target_sw = tb.paragraphs[oi]
                    .line_segs
                    .first()
                    .map(|ls| ls.segment_width)
                    .unwrap_or(0);
                let overflow: Vec<Paragraph> = tb.paragraphs[oi..].to_vec();
                overflow_paras.push((target_sw, overflow));
            }
        }

        // 2단계: 오버플로우 문단을 빈 텍스트박스에 매핑 (sw 매칭)
        let mut result = std::collections::HashMap::new();
        for (target_sw, paras) in overflow_paras {
            // sw가 가장 가까운 빈 텍스트박스 찾기
            let best = empty_targets
                .iter()
                .enumerate()
                .min_by_key(|(_, (_, _, esw))| (target_sw - *esw).abs());
            if let Some((idx, &(pi, ci, _))) = best {
                result.insert((pi, ci), paras);
                empty_targets.remove(idx);
            }
        }
        result
    }

    /// 도형(Shape) 레이아웃 - 시각 요소 + 글상자(TextBox) 포함
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn layout_shape(
        &self,
        tree: &mut PageLayoutContext,
        parent: &mut RenderNode,
        paragraphs: &[Paragraph],
        para_index: usize,
        control_index: usize,
        section_index: usize,
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        body_area: &LayoutRect,
        paper_area: &LayoutRect,
        para_y: f64,
        alignment: Alignment,
        bin_data_content: &[BinDataContent],
        overflow_map: &std::collections::HashMap<(usize, usize), Vec<Paragraph>>,
        clamp_negative_para_offset: bool,
        stored_frame_origin: Option<(f64, f64)>,
    ) {
        if let Some(para) = paragraphs.get(para_index) {
            self.layout_host_shape(
                tree,
                parent,
                para,
                para_index,
                control_index,
                section_index,
                styles,
                col_area,
                body_area,
                paper_area,
                para_y,
                alignment,
                bin_data_content,
                overflow_map,
                clamp_negative_para_offset,
                stored_frame_origin,
            );
        }
    }

    /// `layout_shape` 와 같지만 앵커 문단을 직접 받는다. 각주 문단처럼 본문 문단 배열에 없는
    /// 문단은 `para_index` 가 배열 번호가 아니라 렌더 트리의 주소 표식이다.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn layout_host_shape(
        &self,
        tree: &mut PageLayoutContext,
        parent: &mut RenderNode,
        para: &Paragraph,
        para_index: usize,
        control_index: usize,
        section_index: usize,
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        body_area: &LayoutRect,
        paper_area: &LayoutRect,
        para_y: f64,
        alignment: Alignment,
        bin_data_content: &[BinDataContent],
        overflow_map: &std::collections::HashMap<(usize, usize), Vec<Paragraph>>,
        clamp_negative_para_offset: bool,
        stored_frame_origin: Option<(f64, f64)>,
    ) {
        let ctrl = match para.controls.get(control_index) {
            Some(c) => c,
            None => return,
        };

        // 수식 컨트롤 처리
        if let Control::Equation(eq) = ctrl {
            // 인라인 좌표가 등록되어 있으면 paragraph_layout에서 이미 렌더링됨 → 스킵
            let inline_pos =
                tree.get_inline_shape_position(section_index, para_index, control_index, None);
            if inline_pos.is_some() {
                return;
            }

            self.layout_floating_equation(
                tree,
                parent,
                eq,
                section_index,
                para_index,
                control_index,
                col_area,
                body_area,
                paper_area,
                para_y,
                alignment,
            );
            return;
        }

        // [#6266] 비-TAC 양식 개체 — 자기 배치(기준·정렬·오프셋)대로 놓는다.
        // 종전에는 IR 에 배치가 없어 인라인으로만 그려졌다.
        if let Control::Form(form) = ctrl {
            if form.common.treat_as_char {
                return;
            }
            let (form_x, form_y) =
                self.form_object_origin(&form.common, col_area, body_area, paper_area, para_y);
            let form_w = hwpunit_to_px(form.common.width.max(form.width) as i32, self.dpi);
            let form_h = hwpunit_to_px(form.common.height.max(form.height) as i32, self.dpi);
            let form_node = RenderNode::new(
                tree.next_id(),
                RenderNodeType::FormObject(FormObjectNode {
                    form_type: form.form_type,
                    caption: form.caption.clone(),
                    text: form.text.clone(),
                    display_text: FormObjectNode::form_display_text(form),
                    appearance: crate::renderer::form_appearance::FormAppearance::resolve(
                        form,
                        styles,
                        para.char_shape_id_at(
                            para.logical_control_positions()
                                .get(control_index)
                                .copied()
                                .unwrap_or(0),
                        )
                        .unwrap_or(0),
                        self.dpi,
                    ),
                    fore_color: super::paragraph_layout::form_color_to_css(form.fore_color),
                    back_color: super::paragraph_layout::form_color_to_css(form.back_color),
                    value: form.value,
                    enabled: form.enabled,
                    section_index,
                    para_index,
                    control_index,
                    name: form.name.clone(),
                    cell_location: None,
                }),
                BoundingBox::new(form_x, form_y, form_w, form_h),
            );
            parent.children.push(form_node);
            return;
        }

        let shape = match ctrl {
            Control::Shape(s) => s.as_ref(),
            _ => return,
        };
        let running_rule = (self.profile.get().hwp3_native_layout()
            && !self.profile.get().session_edited()
            && matches!(
                parent.node_type,
                RenderNodeType::Header | RenderNodeType::Footer
            )
            && para.text.is_empty()
            && matches!(para.controls.as_slice(), [Control::Shape(_)])
            && para.line_segs.len() == 1)
            .then(|| source_line_frame::hwp3_running_rule(shape))
            .flatten();
        let shape = running_rule.as_ref().unwrap_or(shape);

        let common = shape.common();
        // [#6185] 세로 오프셋이 **자기 높이의 정확한 음수**인 자리차지 글상자는 그
        // 값이 배치 의도가 아니라 자기 변위 잔재다 — 한글은 무시하고 문단 자리에
        // 그린다(156570535 2쪽: offset -3736 = -(높이 3736), 한글 글상자 상단
        // 514.7 로 표 하단 499.5 아래. 적용하면 465.5 로 49.8px 올라가 표 둘째
        // 행을 통째로 덮는다). #6110 의 `vpos == 그림 높이` 자기-변위 지문과 같은 축.
        //
        // 지문이 **정확 일치**일 때만 발동한다 — 임의의 음수 오프셋은 실제 위치
        // 지정이므로 종전대로 적용한다.
        let self_displacement_offset = !common.treat_as_char
            && matches!(
                common.text_wrap,
                crate::model::shape::TextWrap::TopAndBottom
            )
            && matches!(common.vert_rel_to, crate::model::shape::VertRelTo::Para)
            && matches!(
                common.vert_align,
                crate::model::shape::VertAlign::Top | crate::model::shape::VertAlign::Inside
            )
            && common.height > 0
            && i64::from(crate::renderer::float_placement::signed_hwpunit(
                common.vertical_offset,
            )) == -i64::from(common.height as i32);
        // '쪽 영역 안으로 제한'(`flow_with_text`)인 글 앞·뒤 도형도 문단 기준 음수 세로
        // 오프셋을 0 으로 본다. 한/글 12.30 Mac 에서 #8324 타원(문단 기준·위 정렬, -876)을
        // 글 앞·글 뒤로 열면 문단 위끝에 그리고, 제한을 끄면 876 만큼 위에 그린다. 글이
        // 비켜 가지 않는 배치라 조판 점유는 바뀌지 않는다.
        let overlay_offset =
            crate::renderer::float_placement::para_overlay_vertical_offset_hu(common);
        // 자리차지 도형·묶음도 자리차지 그림(#8852)과 같은 규칙이다. 본문 흐름은 이미 오프셋을
        // 0 으로 보고 예약하므로 그리는 자리만 앵커 줄로 맞춘다(한/글 2020: 우체국보험 노인
        // 요양사업 검토 65쪽 그림 두 장 묶음 — 오프셋 -1330HU, 묶음 위끝 94.5px = 본문 위끝).
        let topbottom_offset =
            crate::renderer::float_placement::body_para_topbottom_vertical_offset_hu(common);
        let clamps_negative_offset = clamp_negative_para_offset
            || overlay_offset != common.vertical_offset as i32
            || topbottom_offset != common.vertical_offset as i32;
        let adjusted_common;
        let common_for_position = if self_displacement_offset
            || clamps_negative_offset
                && !common.treat_as_char
                && matches!(common.vert_rel_to, crate::model::shape::VertRelTo::Para)
                && matches!(
                    common.vert_align,
                    crate::model::shape::VertAlign::Top | crate::model::shape::VertAlign::Inside
                )
                && (common.vertical_offset as i32) < 0
        {
            adjusted_common = {
                let mut common = common.clone();
                common.vertical_offset = 0;
                common
            };
            &adjusted_common
        } else {
            common
        };

        let (mut shape_w, mut shape_h) =
            self.resolve_object_size(common, col_area, body_area, paper_area);
        if let Some(required) = shape.restricted_textbox_table_height_hu() {
            shape_h = shape_h.max(hwpunit_to_px(required, self.dpi));
        }
        if let Some(saved_height) = overlay_textbox::saved_line_box_height(shape, self.dpi) {
            shape_h = shape_h.max(saved_height);
        }
        if let Some(saved_height) = overlay_textbox::saved_paragraphs_box_height(shape, self.dpi) {
            shape_h = shape_h.max(saved_height);
        }

        if shape
            .drawing()
            .and_then(|drawing| drawing.text_box.as_ref())
            .is_some_and(textbox_contains_non_tac_picture)
        {
            let sa = shape.shape_attr();
            let cur_w = hwpunit_to_px(sa.current_width as i32, self.dpi);
            let cur_h = hwpunit_to_px(sa.current_height as i32, self.dpi);
            if cur_w > shape_w && cur_w > 0.0 {
                shape_w = cur_w;
            }
            if cur_h > shape_h && cur_h > 0.0 {
                shape_h = cur_h;
            }
        }

        // 부동 글상자의 내용 하한은 원점을 정하기 전에 확정한다. 아래 정렬,
        // 쪽 안 제한, 캡션과 실제 paint가 같은 높이·같은 글줄을 소비한다.
        // 묶음/셀의 직접 배치는 각 로컬·아핀 프레임의 소유를 유지한다.
        let prepared_textbox = if !extract_shape_transform(shape.shape_attr()).has_transform() {
            overlay_textbox::prepare(shape, shape_w, shape_h, styles, self.dpi)
        } else {
            None
        };
        if let Some(prepared) = &prepared_textbox {
            shape_h = prepared.height;
        }
        let shape = prepared_textbox
            .as_ref()
            .map_or(shape, |prepared| &prepared.shape);

        // 문단 여백 반영: Para 기준 위치 지정 시 문단의 왼쪽/오른쪽 여백 고려
        // composed 데이터가 없으므로 문단에서 직접 para_shape_id 사용
        let composed_para = styles.para_styles.get(para.para_shape_id as usize);
        let para_margin_left = composed_para.map(|ps| ps.margin_left).unwrap_or(0.0);
        let para_margin_right = composed_para.map(|ps| ps.margin_right).unwrap_or(0.0);

        // 인라인 Shape: paragraph_layout에서 계산된 좌표가 있으면 사용
        let inline_pos = if common.treat_as_char {
            tree.get_inline_shape_position(section_index, para_index, control_index, None)
        } else {
            None
        };
        // [Issue #476] treat_as_char Shape는 paragraph_layout이 inline_pos 등록 후
        // 본 함수가 그려야 한다. inline_pos 가 없는 경우는 paginator 가 PageItem::Shape 를
        // 잘못된 페이지(박스가 속한 line이 라우팅되지 않은 페이지)에 등록한 결과이며,
        // compute_object_position fallback 으로 그리면 절대 좌표(예: 문단 오프셋=0,0)
        // 기준의 잘못된 위치에 박스가 출현한다 (= 다른 paragraph 영역에 침범).
        // 본질 수정 전까지(paginator A 단계) fallback 그리기를 차단한다.
        // 머리말/꼬리말 HWP3 선 개체는 inline 좌표 등록 없이 들어오는 경우가 있다.
        // 본문 TAC 안전장치는 유지하되 Header/Footer 선만 기존 위치 계산으로 복원한다.
        let allow_header_footer_line_fallback =
            clamp_negative_para_offset && matches!(shape, ShapeObject::Line(_));
        if common.treat_as_char && inline_pos.is_none() && !allow_header_footer_line_fallback {
            if std::env::var("RHWP_DEBUG_LAYOUT").is_ok() {
                eprintln!(
                    "[#476 skip] inline Shape without inline_pos: sec={} para={} ci={}",
                    section_index, para_index, control_index
                );
            }
            return;
        }

        // 통합 좌표 계산 (layout_body_picture와 동일 로직)
        let shape_container = LayoutRect {
            x: col_area.x + para_margin_left,
            y: para_y,
            width: col_area.width - para_margin_left - para_margin_right,
            height: col_area.height - (para_y - col_area.y).max(0.0),
        };
        // 조판이 원본 프레임으로 확정한 잉크 원점은 paint에서 다시 추정하지 않는다.
        let (shape_x, shape_y) = if let Some(origin) =
            stored_frame_origin.filter(|_| prepared_textbox.is_none())
        {
            origin
        } else if let Some((ix, iy)) = inline_pos {
            (ix, iy)
        } else {
            let (mut x, mut y) = self.compute_object_position(
                common_for_position,
                shape_w,
                shape_h,
                &shape_container,
                col_area,
                body_area,
                paper_area,
                para_y,
                alignment,
            );
            let overlay_margin =
                crate::renderer::float_placement::overlay_shape_margin_origin_hu(shape);
            x += hwpunit_to_px(overlay_margin.0, self.dpi);
            y += hwpunit_to_px(overlay_margin.1, self.dpi);
            y += hwpunit_to_px(
                crate::renderer::float_placement::topbottom_shape_top_margin_hu(common)
                    + crate::renderer::float_placement::beside_shape_top_margin_hu(common),
                self.dpi,
            );
            // [#5808] 어울림(Square) **도형**의 왼쪽 바깥여백은 한글이 가로 위치에
            // 가산한다 (156518601 1쪽 묶음: 오프셋 29138+여백 566 HU = 471.6px,
            // 한글 실측 471.3 — 미가산이면 7.2px 왼쪽). 그림은 반대 계약이 이미
            // 핀돼 있다(#3821: 그림의 om_left 는 wrap 간격이지 위치 이동이 아님) —
            // 그림 경로가 함께 쓰는 compute_object_position 이 아니라 도형 호출부
            // 에서만 가산한다. 실측이 Left 정렬뿐이라 Center/Right 는 종전 유지.
            // 위 여백(#8399)과 Tight·Through 도 같은 바깥 상자 규칙이다. 위 여백을 이미 안쪽으로
            // 들이는 자리차지 도형의 왼쪽도 같다(156664528 문단 17: 오프셋 −907 + 여백 907).
            if (crate::renderer::float_placement::shape_wraps_beside_text(common)
                || !common.treat_as_char && common.text_wrap == TextWrap::TopAndBottom)
                && matches!(
                    common.horz_align.on_page(self.current_page_number.get()),
                    crate::model::shape::HorzAlign::Left | crate::model::shape::HorzAlign::Inside
                )
            {
                x += hwpunit_to_px(i32::from(common.margin.left), self.dpi);
            }
            // 자리차지 OLE의 위 여백은 잉크 원점과 본문 예약 높이에 함께 속한다.
            // 일반 문단도 단 이월과 동일한 확정 프레임을 소비한다.
            let y = crate::renderer::float_placement::column_ole_placement(shape, para_y, self.dpi)
                .map_or(y, |placement| placement.table_top);
            (x, y)
        };

        // 캡션 높이 및 간격 계산
        let caption_opt = shape_caption_for_layout(shape);
        let caption = caption_opt.as_ref();
        let caption_height = self.calculate_caption_height(&caption_opt, styles);
        let caption_spacing = caption
            .map(|c| hwpunit_to_px(c.spacing as i32, self.dpi))
            .unwrap_or(0.0);

        use crate::model::shape::CaptionDirection;

        // 캡션 방향에 따라 도형 위치 오프셋 계산
        let (caption_top_offset, caption_left_offset) = if let Some(c) = caption {
            match c.direction {
                CaptionDirection::Top => (caption_height + caption_spacing, 0.0),
                CaptionDirection::Left => {
                    let cw = hwpunit_to_px(c.width as i32, self.dpi);
                    (0.0, cw + caption_spacing)
                }
                _ => (0.0, 0.0),
            }
        } else {
            (0.0, 0.0)
        };
        // [Issue #2075] restrictInPage(flow_with_text, HWP5 attr bit 13) 하단 클램프.
        // layout_body_picture(PR #2033, 이슈 #2032)에는 이 클램프가 있으나 도형 경로엔
        // 빠져 있었다("layout_body_picture와 동일 로직" 주석과 달리 미갱신). vert=Para +
        // 큰 vertOffset + restrictInPage=on 인 floating 도형이 페이지 밖 좌표로 계산되면
        // 어느 페이지에도 그려지지 않아 완전 소실됐다. 표/그림 동등 로직과 동일 시멘틱으로
        // 캡션 포함 프레임 하단이 단 영역을 넘으면 안으로 끌어들인다(상단 bleed 는 유지).
        // restrictInPage=off 는 현행 유지(한컴 정합: 쪽 영역 이탈 허용).
        let shape_y = if !common.treat_as_char
            && common.flow_with_text
            && matches!(common.vert_rel_to, crate::model::shape::VertRelTo::Para)
            // 머리말·꼬리말 도형은 본문 흐름에 참여하지 않는다. 구분선처럼
            // 밴드 밖으로 뻗는 개체를 밴드 높이에 맞추면 유효한 문단 오프셋이
            // 사라져 제목을 가로지른다. 본문 개체의 단 내부 제한만 적용한다.
            && !matches!(
                parent.node_type,
                RenderNodeType::Header | RenderNodeType::Footer
            ) {
            let total_h = captioned_shape_height_px(shape_h, &caption_opt, self.dpi);
            let body_bottom = col_area.y + col_area.height - total_h;
            shape_y.min(body_bottom.max(col_area.y))
        } else {
            shape_y
        };
        let adjusted_shape_x = shape_x + caption_left_offset;
        let adjusted_shape_y = shape_y + caption_top_offset;

        // 도형 타입별 렌더 노드 생성
        self.layout_shape_object(
            tree,
            parent,
            shape,
            adjusted_shape_x,
            adjusted_shape_y,
            shape_w,
            shape_h,
            section_index,
            para_index,
            control_index,
            styles,
            bin_data_content,
            overflow_map,
            &[],
            None, // [Task #1138] 본문 도형 — 셀 정보 없음
            false,
            None,
        );

        if matches!(shape, ShapeObject::Ole(_)) && !common.treat_as_char && para.text.is_empty() {
            push_ole_empty_para_end_anchor(
                tree,
                parent,
                adjusted_shape_x + shape_w,
                adjusted_shape_y,
                para,
                section_index,
                para_index,
                styles,
            );
        }

        // 묶음 자식의 글줄은 셀 주소를 소유하며 바깥의 빈 본문 문단을 대신하지 않는다.
        // 조판이 생략한 host 줄의 캐럿은 확정된 본문 흐름 원점에 남긴다. 개체 bbox나 자식
        // 글상자 좌표로 추측하지 않고 기존 숨은 문단 표시기를 재사용하며 전진·인쇄는 바꾸지 않는다.
        if matches!(shape, ShapeObject::Group(_))
            && !common.treat_as_char
            && para.text.trim().is_empty()
            // 머리말·꼬리말·각주의 전용 편집 주소를 본문 주소로 만들지 않는다.
            && matches!(parent.node_type, RenderNodeType::Column(_) | RenderNodeType::Body { .. })
        {
            fn has_body_caret(node: &RenderNode, section: usize, para: usize) -> bool {
                matches!(&node.node_type, RenderNodeType::TextRun(run)
                    if run.section_index == Some(section) && run.para_index == Some(para)
                    && run.cell_context.is_none() && run.char_start.is_some())
                    || node
                        .children
                        .iter()
                        .any(|child| has_body_caret(child, section, para))
            }
            if !has_body_caret(parent, section_index, para_index) {
                let composed = compose_paragraph(para);
                self.layout_hidden_paragraph_marker(
                    tree,
                    parent,
                    para,
                    "",
                    &composed,
                    styles,
                    col_area,
                    para_y,
                    section_index,
                    para_index,
                );
            }
        }

        // 캡션 렌더링
        if let Some(caption) = caption {
            use crate::model::shape::CaptionVertAlign;
            let body_caption = matches!(
                parent.node_type,
                RenderNodeType::Column(_) | RenderNodeType::Body { .. }
            );
            // '여백 부분까지 너비 확대'면 위·아래 캡션이 왼쪽·오른쪽 바깥 여백까지 넓어진다(한컴 12.30).
            let ext_left = hwpunit_to_px(
                caption.margin_extension_left(&common.margin) as i32,
                self.dpi,
            );
            let ext_w = hwpunit_to_px(
                caption.text_width(common.width, &common.margin) as i32 - common.width as i32,
                self.dpi,
            )
            .max(0.0);
            let (cap_x, cap_w, cap_y) = match caption.direction {
                CaptionDirection::Top => (adjusted_shape_x - ext_left, shape_w + ext_w, shape_y),
                CaptionDirection::Bottom => (
                    adjusted_shape_x - ext_left,
                    shape_w + ext_w,
                    adjusted_shape_y + shape_h + caption_spacing,
                ),
                CaptionDirection::Left | CaptionDirection::Right => {
                    let cw = hwpunit_to_px(caption.width as i32, self.dpi);
                    let cx = if caption.direction == CaptionDirection::Left {
                        shape_x
                    } else {
                        adjusted_shape_x + shape_w + caption_spacing
                    };
                    // Left/Right 캡션의 세로 정렬
                    let cy = match caption.vert_align {
                        CaptionVertAlign::Top => adjusted_shape_y,
                        CaptionVertAlign::Center => {
                            adjusted_shape_y + (shape_h - caption_height).max(0.0) / 2.0
                        }
                        CaptionVertAlign::Bottom => {
                            adjusted_shape_y + (shape_h - caption_height).max(0.0)
                        }
                    };
                    (cx, cw, cy)
                }
            };
            let caption_first = parent.children.len();
            self.layout_caption(
                tree,
                parent,
                caption,
                styles,
                col_area,
                cap_x,
                cap_w,
                cap_y,
                bin_data_content,
                // 표 캡션처럼 셀 65534 주소를 달아 캡션 글의 캐럿·누르기가 셀 API로 이어지게 한다.
                // 머리말·꼬리말·바탕쪽 개체에는 본문 주소를 만들지 않는다.
                body_caption.then(|| super::CellContext {
                    in_textbox: false,
                    parent_para_index: para_index,
                    path: vec![super::CellPathEntry {
                        control_index,
                        cell_index: 65534,
                        cell_para_index: 0,
                        text_direction: 0,
                    }],
                }),
                CaptionOwner::new(
                    Some(section_index),
                    Some(para_index),
                    Some(control_index),
                    CaptionControlKind::Shape,
                ),
            );
            Self::clip_side_caption(
                parent,
                caption_first,
                caption,
                cap_x,
                cap_w,
                adjusted_shape_y,
                adjusted_shape_y + shape_h,
            );
        }
    }

    /// 회전이 있는 그룹 자식 도형을 전체 아핀 변환으로 렌더링한다.
    /// HWPX/HWP renderingInfo is already composed within the top-level group
    /// coordinate system. Apply only that top-level group anchor; nested group
    /// bboxes are structural and must not be applied as another translation.
    /// sa: 자식의 ShapeComponentAttr (아핀 행렬 포함)
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn layout_group_child_affine(
        &self,
        tree: &mut PageLayoutContext,
        parent: &mut RenderNode,
        child: &crate::model::shape::ShapeObject,
        group_origin_x: f64,
        group_origin_y: f64,
        sa: &crate::model::shape::ShapeComponentAttr,
        section_index: usize,
        para_index: usize,
        control_index: usize,
        styles: &ResolvedStyleSet,
        bin_data_content: &[BinDataContent],
        parent_cell_path: &[CellPathEntry],
    ) {
        use crate::model::shape::ShapeObject;

        // 아핀 변환: (x', y') = (a*x + b*y + tx, c*x + d*y + ty)
        // x, y는 원본 좌표(HWP units), 결과는 그룹 로컬 좌표(HWP units)
        let a = sa.render_sx;
        let b = sa.render_b;
        let tx = sa.render_tx;
        let c = sa.render_c;
        let d = sa.render_sy;
        let ty = sa.render_ty;

        // HWP 좌표를 아핀 변환 후 페이지 절대 좌표(px)로 변환하는 헬퍼.
        let transform_pt = |ox: f64, oy: f64| -> (f64, f64) {
            let gx = a * ox + b * oy + tx;
            let gy = c * ox + d * oy + ty;
            (
                group_origin_x + hwpunit_to_px(gx as i32, self.dpi),
                group_origin_y + hwpunit_to_px(gy as i32, self.dpi),
            )
        };

        match child {
            ShapeObject::Polygon(poly) => {
                let (style, gradient) = drawing_to_shape_style(&poly.drawing, self.dpi);
                let mut commands = Vec::new();
                let mut min_x = f64::MAX;
                let mut min_y = f64::MAX;
                let mut max_x = f64::MIN;
                let mut max_y = f64::MIN;
                for (i, pt) in poly.points.iter().enumerate() {
                    let (px, py) = transform_pt(pt.x as f64, pt.y as f64);
                    min_x = min_x.min(px);
                    min_y = min_y.min(py);
                    max_x = max_x.max(px);
                    max_y = max_y.max(py);
                    if i == 0 {
                        commands.push(PathCommand::MoveTo(px, py));
                    } else {
                        commands.push(PathCommand::LineTo(px, py));
                    }
                }
                if poly.points.len() >= 3 {
                    let first = &poly.points[0];
                    let last = &poly.points[poly.points.len() - 1];
                    if first.x == last.x && first.y == last.y {
                        commands.push(PathCommand::ClosePath);
                    }
                }
                let bbox_w = (max_x - min_x).max(0.0);
                let bbox_h = (max_y - min_y).max(0.0);
                let node_id = tree.next_id();
                let mut path_node = PathNode::new(commands, style, gradient);
                path_stroke_arrows::publish(&mut path_node, &poly.drawing);
                let node = RenderNode::new(
                    node_id,
                    RenderNodeType::Path(path_node),
                    BoundingBox::new(min_x, min_y, bbox_w, bbox_h),
                );
                parent.children.push(node);
            }
            ShapeObject::Line(line) => {
                let (x1, y1) = transform_pt(line.start.x as f64, line.start.y as f64);
                let (x2, y2) = transform_pt(line.end.x as f64, line.end.y as f64);
                let node_id = tree.next_id();
                let (mut kind, bbox) =
                    affine_line::rendered_line(line, (x1, y1), (x2, y2), self.dpi);
                if let RenderNodeType::Line(rendered) = &mut kind {
                    rendered.section_index = Some(section_index);
                    rendered.para_index = Some(para_index);
                    rendered.control_index = Some(control_index);
                }
                let node = RenderNode::new(node_id, kind, bbox);
                parent.children.push(node);
            }
            ShapeObject::Curve(curve) => {
                let (style, gradient) = drawing_to_shape_style(&curve.drawing, self.dpi);
                let commands = curve_geometry::commands(curve, |ox, oy| {
                    // 보간한 원본 단위를 정수로 잘라 접선과 변환 배율을 바꾸지 않는다.
                    (
                        group_origin_x + (a * ox + b * oy + tx) * self.dpi / 7200.0,
                        group_origin_y + (c * ox + d * oy + ty) * self.dpi / 7200.0,
                    )
                });
                let Some(bbox) = curve_geometry::control_bounds(&commands) else {
                    return;
                };
                let node_id = tree.next_id();
                let mut path_node = PathNode::new(commands, style, gradient);
                path_stroke_arrows::publish(&mut path_node, &curve.drawing);
                let node = RenderNode::new(node_id, RenderNodeType::Path(path_node), bbox);
                parent.children.push(node);
            }
            ShapeObject::Arc(arc) if quarter_arc::spans_quarter(arc) => {
                // 회전·대칭한 호: 외접 상자에서는 호가 지나는 사분면을 잃는다(한/글 2020:
                // 알루미늄 가공산업 연구계획서 9쪽 묶음의 양방향 화살표 호 세 개).
                let commands = quarter_arc::commands(arc, |ox, oy| {
                    (
                        group_origin_x + (a * ox + b * oy + tx) * self.dpi / 7200.0,
                        group_origin_y + (c * ox + d * oy + ty) * self.dpi / 7200.0,
                    )
                });
                let Some(bbox) = curve_geometry::control_bounds(&commands) else {
                    return;
                };
                let (style, gradient) = drawing_to_shape_style(&arc.drawing, self.dpi);
                let node_id = tree.next_id();
                let mut path_node = PathNode::new(commands, style, gradient);
                path_stroke_arrows::publish(&mut path_node, &arc.drawing);
                path_node.section_index = Some(section_index);
                path_node.para_index = Some(para_index);
                path_node.control_index = Some(control_index);
                let node = RenderNode::new(node_id, RenderNodeType::Path(path_node), bbox);
                parent.children.push(node);
            }
            ShapeObject::Rectangle(rect) => {
                // 회전된 사각형: 4꼭짓점을 아핀 변환하여 다각형으로 렌더링
                let ow = sa.original_width as f64;
                let oh = sa.original_height as f64;
                let corners = [(0.0, 0.0), (ow, 0.0), (ow, oh), (0.0, oh)];
                let (style, gradient) = drawing_to_shape_style(&rect.drawing, self.dpi);
                let mut commands = Vec::new();
                let mut min_x = f64::MAX;
                let mut min_y = f64::MAX;
                let mut max_x = f64::MIN;
                let mut max_y = f64::MIN;
                for (i, &(ox, oy)) in corners.iter().enumerate() {
                    let (px, py) = transform_pt(ox, oy);
                    min_x = min_x.min(px);
                    min_y = min_y.min(py);
                    max_x = max_x.max(px);
                    max_y = max_y.max(py);
                    if i == 0 {
                        commands.push(PathCommand::MoveTo(px, py));
                    } else {
                        commands.push(PathCommand::LineTo(px, py));
                    }
                }
                commands.push(PathCommand::ClosePath);
                let node_id = tree.next_id();
                let node = RenderNode::new(
                    node_id,
                    RenderNodeType::Path(PathNode::new(commands, style, gradient)),
                    BoundingBox::new(
                        min_x,
                        min_y,
                        (max_x - min_x).max(0.0),
                        (max_y - min_y).max(0.0),
                    ),
                );
                parent.children.push(node);
            }
            ShapeObject::Ellipse(ellipse) => {
                // 회전된 타원: 원래 상자에 내접한 타원을 베지어 4개로 만들어 아핀 변환한다.
                // 아핀 변환은 베지어 제어점에 그대로 적용되므로 모양이 정확히 유지된다.
                // 두 모서리 AABB 폴백은 회전 타원을 축 정렬 타원으로 찌그러뜨렸다.
                let (rx, ry) = (
                    sa.original_width as f64 / 2.0,
                    sa.original_height as f64 / 2.0,
                );
                let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
                let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
                let (style, gradient) = drawing_to_shape_style(&ellipse.drawing, self.dpi);
                let patterned = style.stroke_color.is_some() && style.stroke_dash.is_hwp_pattern();
                let commands = crate::renderer::ellipse::outline(patterned, |x, y| {
                    let (px, py) = transform_pt(rx + rx * x, ry + ry * y);
                    min_x = min_x.min(px);
                    min_y = min_y.min(py);
                    max_x = max_x.max(px);
                    max_y = max_y.max(py);
                    (px, py)
                });
                let node_id = tree.next_id();
                parent.children.push(RenderNode::new(
                    node_id,
                    RenderNodeType::Path(PathNode::new(commands, style, gradient)),
                    BoundingBox::new(min_x, min_y, max_x - min_x, max_y - min_y),
                ));
            }
            _ => {
                // 그 외 도형(그림, 축이 기운 호 등): 기본 AABB 방식 폴백
                let (p0x, p0y) = transform_pt(0.0, 0.0);
                let (p1x, p1y) = transform_pt(sa.original_width as f64, sa.original_height as f64);
                let child_x = p0x.min(p1x);
                let child_y = p0y.min(p1y);
                let child_w = (p1x - p0x).abs();
                let child_h = (p1y - p0y).abs();
                let empty_map = std::collections::HashMap::new();
                // 자식의 render 행렬은 최상위 묶음 로컬 좌표계로 합성돼 있다. 중첩 묶음
                // 자식도 회전 없는 분기와 같이 최상위 묶음 원점을 물려받아야 한다.
                // 물려받지 않으면 group_level > 0 묶음이 용지 원점(0,0)에서 그려진다.
                self.layout_shape_object_with_group_origin(
                    tree,
                    parent,
                    child,
                    child_x,
                    child_y,
                    child_w,
                    child_h,
                    section_index,
                    para_index,
                    control_index,
                    styles,
                    bin_data_content,
                    &empty_map,
                    parent_cell_path,
                    None, // [Task #1138] TODO: layout_group_child_affine 에 cell ctx propagate (별도 후속)
                    true,
                    Some((group_origin_x, group_origin_y)),
                    None,
                );
            }
        }
    }

    /// 개별 ShapeObject를 렌더 노드로 변환한다.
    /// base_x/y는 도형의 절대 좌표, w/h는 도형 크기.
    /// parent_cell_path: 중첩 글상자/표에서 상위 경로 (최상위 도형이면 빈 슬라이스)
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn layout_shape_object(
        &self,
        tree: &mut PageLayoutContext,
        parent: &mut RenderNode,
        shape: &crate::model::shape::ShapeObject,
        base_x: f64,
        base_y: f64,
        w: f64,
        h: f64,
        section_index: usize,
        para_index: usize,
        control_index: usize,
        styles: &ResolvedStyleSet,
        bin_data_content: &[BinDataContent],
        overflow_map: &std::collections::HashMap<(usize, usize), Vec<Paragraph>>,
        parent_cell_path: &[CellPathEntry],
        // [Task #1138] 표 셀 내 도형인 경우: (cell_idx, cell_para_idx, outer_table_ctrl_idx)
        table_cell_ref: Option<(usize, usize, usize)>,
        // 그룹 자식은 renderingInfo 행렬로 이미 위치/대칭이 반영되어 있으므로
        // ShapeComponentAttr의 flip/rotation을 다시 SVG transform으로 적용하지 않는다.
        matrix_positioned: bool,
        edit_source: Option<(usize, usize, &CellContext)>,
    ) {
        self.layout_shape_object_with_group_origin(
            tree,
            parent,
            shape,
            base_x,
            base_y,
            w,
            h,
            section_index,
            para_index,
            control_index,
            styles,
            bin_data_content,
            overflow_map,
            parent_cell_path,
            table_cell_ref,
            matrix_positioned,
            None,
            edit_source,
        );
    }

    /// 일반/연결 직선의 한 점을 HWP5 `renderingInfo` 좌표계로 변환한다.
    ///
    /// 보통의 양수 축척은 호출부가 이미 `render_w/original_size`로 적용한다. 다만
    /// 음수 축척·이동·전단이 있는 경우에는 그 절댓값만 쓰면 시작과 끝이 뒤집혀
    /// 화살표의 방향까지 반대가 된다. 묶음 자식은 이미 별도 affine 경로를 지나므로
    /// 여기서는 top-level 직선만 보정한다.
    fn line_point_in_rendering_frame(
        &self,
        line: &crate::model::shape::LineShape,
        render_x: f64,
        render_y: f64,
        sx: f64,
        sy: f64,
        matrix_positioned: bool,
        x: i32,
        y: i32,
    ) -> (f64, f64) {
        let sa = &line.drawing.shape_attr;
        let uses_signed_affine = !matrix_positioned
            && (source_line_frame::owns_axis_rotation(line)
                || sa.render_sx < 0.0
                || sa.render_sy < 0.0
                || sa.render_b.abs() > 1e-6
                || sa.render_c.abs() > 1e-6
                || sa.render_tx.abs() > 1e-6
                || sa.render_ty.abs() > 1e-6);
        if uses_signed_affine
            && [
                sa.render_sx,
                sa.render_b,
                sa.render_tx,
                sa.render_c,
                sa.render_sy,
                sa.render_ty,
            ]
            .iter()
            .all(|value| value.is_finite())
        {
            let x_hu = sa.render_sx * f64::from(x) + sa.render_b * f64::from(y) + sa.render_tx;
            let y_hu = sa.render_c * f64::from(x) + sa.render_sy * f64::from(y) + sa.render_ty;
            return (
                render_x + x_hu * self.dpi / crate::renderer::HWPUNIT_PER_INCH,
                render_y + y_hu * self.dpi / crate::renderer::HWPUNIT_PER_INCH,
            );
        }

        let (point_x, point_y, sx, sy) = group_point_frame(
            sa,
            matrix_positioned,
            (render_x, render_y),
            (
                hwpunit_to_px(sa.original_width as i32, self.dpi) * sx,
                hwpunit_to_px(sa.original_height as i32, self.dpi) * sy,
            ),
            (sx, sy),
        );
        (
            point_x + hwpunit_to_px(x, self.dpi) * sx,
            point_y + hwpunit_to_px(y, self.dpi) * sy,
        )
    }

    /// 일반 직선의 두 끝점을 HWP5 `renderingInfo` 좌표계로 변환한다.
    fn line_endpoints_in_rendering_frame(
        &self,
        line: &crate::model::shape::LineShape,
        render_x: f64,
        render_y: f64,
        sx: f64,
        sy: f64,
        matrix_positioned: bool,
    ) -> ((f64, f64), (f64, f64)) {
        line_direction::endpoints(
            line.started_right_or_bottom,
            self.line_point_in_rendering_frame(
                line,
                render_x,
                render_y,
                sx,
                sy,
                matrix_positioned,
                line.start.x,
                line.start.y,
            ),
            self.line_point_in_rendering_frame(
                line,
                render_x,
                render_y,
                sx,
                sy,
                matrix_positioned,
                line.end.x,
                line.end.y,
            ),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn layout_shape_object_with_group_origin(
        &self,
        tree: &mut PageLayoutContext,
        parent: &mut RenderNode,
        shape: &crate::model::shape::ShapeObject,
        base_x: f64,
        base_y: f64,
        w: f64,
        h: f64,
        section_index: usize,
        para_index: usize,
        control_index: usize,
        styles: &ResolvedStyleSet,
        bin_data_content: &[BinDataContent],
        overflow_map: &std::collections::HashMap<(usize, usize), Vec<Paragraph>>,
        parent_cell_path: &[CellPathEntry],
        // [Task #1138] 표 셀 내 도형인 경우: (cell_idx, cell_para_idx, outer_table_ctrl_idx)
        table_cell_ref: Option<(usize, usize, usize)>,
        // 그룹 자식은 renderingInfo 행렬로 이미 위치/대칭이 반영되어 있으므로
        // ShapeComponentAttr의 flip/rotation을 다시 SVG transform으로 적용하지 않는다.
        matrix_positioned: bool,
        inherited_group_origin: Option<(f64, f64)>,
        edit_source: Option<(usize, usize, &CellContext)>,
    ) {
        use crate::model::shape::ShapeObject;

        // 독립 개체의 배치 원점은 그림자를 포함한다. 본체와 내부 텍스트가
        // 같은 원점을 소비하도록 실제 좌표를 만들기 전에 한 번 이동한다.
        // 묶음 자식은 renderingInfo가 정한 본체 원점을 그대로 보존한다.
        let (base_x, base_y) = if !matrix_positioned {
            let unit = self.dpi / super::super::HWPUNIT_PER_INCH;
            // 기울인 도형은 한/글 12.30처럼 기울인 외곽에서 그림자를 잰다.
            let outline = crate::model::shape::shadow::skewed_outline_hu(shape);
            let origin = shape.drawing().and_then(|drawing| {
                crate::model::shape::shadow::extents_hu(
                    drawing.shadow_type,
                    (drawing.shadow_offset_x, drawing.shadow_offset_y),
                    w / unit,
                    h / unit,
                    outline.as_ref(),
                )
            });
            origin.map_or((base_x, base_y), |[x, y, _, _]| {
                (base_x + x * unit, base_y + y * unit)
            })
        } else {
            (base_x, base_y)
        };

        // 공통: 회전/대칭 정보 추출
        let mut transform = if matrix_positioned {
            ShapeTransform::default()
        } else {
            let mut transform = extract_shape_transform(shape.shape_attr());
            let rotation_in_frame = match shape {
                ShapeObject::Line(line) => source_line_frame::owns_axis_rotation(line),
                ShapeObject::Rectangle(rect) => rectangle_fills_saved_axes(rect),
                _ => false,
            };
            if rotation_in_frame {
                transform.rotation = 0.0;
            }
            // Hancom keeps the text of an unrotated, transparent master-page
            // text box legible even when its saved rectangle was reflected.
            // A symmetric, invisible rectangle has no outline to reflect.
            if matches!(parent.node_type, RenderNodeType::MasterPage)
                && transform.rotation == 0.0
                && transform.horz_flip
                && !transform.vert_flip
                && matches!(shape, ShapeObject::Rectangle(rect)
                    if rect.drawing.text_box.is_some()
                        && rect.drawing.border_line.attr & 0x3f == 0
                        && rect.drawing.fill.fill_type == crate::model::style::FillType::None
                        && rect.drawing.shadow_type == 0)
            {
                transform.horz_flip = false;
            }
            transform
        };

        // 기울인 독립 도형은 원래 크기로 그리고 저장 행렬로 기울인다. 개체 틀은 기울인 외접 상자다.
        let (w, h) = match (!matrix_positioned)
            .then(|| skew_page_matrix(shape, base_x, base_y, self.dpi))
            .flatten()
        {
            Some((matrix, width, height)) => {
                transform.skew = Some(matrix);
                (width, height)
            }
            None => (w, h),
        };

        // [Task #1138] 표 셀 내 도형 식별을 위한 cell 정보 추출 (helper)
        let cell_index = table_cell_ref.map(|(ci, _, _)| ci);
        let cell_para_index = table_cell_ref.map(|(_, cpi, _)| cpi);
        let outer_table_control_index = table_cell_ref.map(|(_, _, otci)| otci);
        // 표 셀 도형은 상위 경로 대신 table_cell_ref로 온다(#1138). 글상자 글의 경로는 그 셀부터
        // 시작해야 커서·히트·경로 편집 API가 같은 문단을 가리킨다.
        let textbox_parent_path: Vec<CellPathEntry> = match table_cell_ref {
            Some((cell_idx, cell_para_idx, outer_ctrl)) if parent_cell_path.is_empty() => {
                vec![CellPathEntry {
                    control_index: outer_ctrl,
                    cell_index: cell_idx,
                    cell_para_index: cell_para_idx,
                    text_direction: 0,
                }]
            }
            _ => parent_cell_path.to_vec(),
        };

        // 회전/대칭이 있으면 current 크기로 중앙 배치
        // 그렇지 않으면 호출자가 전달한 w, h를 그대로 사용
        // (그룹 자식은 호출자가 render_sx/sy로 스케일 적용 후 w,h 전달)
        let (render_x, render_y, render_w, render_h) = if transform.has_transform() {
            let sa = shape.shape_attr();
            let cur_w = hwpunit_to_px(sa.current_width as i32, self.dpi);
            let cur_h = hwpunit_to_px(sa.current_height as i32, self.dpi);
            if cur_w > 0.0 && cur_h > 0.0 {
                let cx = base_x + w / 2.0;
                let cy = base_y + h / 2.0;
                (cx - cur_w / 2.0, cy - cur_h / 2.0, cur_w, cur_h)
            } else {
                (base_x, base_y, w, h)
            }
        } else {
            (base_x, base_y, w, h)
        };

        match shape {
            ShapeObject::Rectangle(rect) => {
                // 본문에서 바로 배치하는 도형도 같은 글줄 높이를 소비한다.
                let render_h = if !matrix_positioned && !transform.has_transform() {
                    overlay_textbox::refreshed_line_box_height(shape, self.dpi)
                        .or_else(|| overlay_textbox::saved_line_box_height(shape, self.dpi))
                        .map_or(render_h, |height| render_h.max(height))
                } else {
                    render_h
                };
                // 글상자의 텍스트·채우기와 선의 가시성은 별개다.
                // 그룹 자식도 원본의 명시된 SOLID/NONE을 그대로 소비한다.
                let (style, gradient) = drawing_to_shape_style(&rect.drawing, self.dpi);
                let round_px = if rect.round_rate > 0 {
                    // 한컴 곡률 50%는 반원이다. 짧은 변의 절반이 반지름이며,
                    // 백분율을 적용한 뒤 다시 2로 나누면 50%도 둥근 모서리에 그친다.
                    (rect.round_rate as f64 / 100.0) * render_w.min(render_h)
                } else {
                    0.0
                };
                let node_id = tree.next_id();
                let mut node = RenderNode::new(
                    node_id,
                    RenderNodeType::Rectangle(RectangleNode {
                        section_index: Some(section_index),
                        para_index: Some(para_index),
                        control_index: Some(control_index),
                        transform,
                        cell_index,
                        cell_para_index,
                        outer_table_control_index,
                        drawing_border_width_hu: (rect.drawing.border_line.outline_style == 0
                            && rect.drawing.fill.image.is_none())
                        .then_some(rect.drawing.border_line.width),
                        ..RectangleNode::new(round_px, style, gradient)
                    }),
                    BoundingBox::new(render_x, render_y, render_w, render_h),
                );
                // 이미지 채우기가 있으면 자식으로 이미지 노드 추가
                self.add_image_fill_node(
                    tree,
                    &mut node,
                    &rect.drawing,
                    render_x,
                    render_y,
                    render_w,
                    render_h,
                    bin_data_content,
                );
                compound_rectangle::append_border(tree, &mut node, &rect.drawing);
                // TextBox가 있으면 자식으로 텍스트 레이아웃
                self.layout_textbox_content(
                    tree,
                    &mut node,
                    &rect.drawing,
                    render_x,
                    render_y,
                    render_w,
                    render_h,
                    section_index,
                    para_index,
                    control_index,
                    styles,
                    bin_data_content,
                    overflow_map,
                    &textbox_parent_path,
                    shape.common().treat_as_char,
                    matrix_positioned,
                    textbox_vpos_origin_hu(shape.common(), matrix_positioned),
                    edit_source,
                );
                node.set_rectangle_control_kind(rect.control_kind());
                parent.children.push(node);
            }
            ShapeObject::Line(line) => {
                // 선 종류 "없음"(0)은 그리지 않는다. 사각형 등은 drawing_to_shape_style 이
                // 같은 규칙으로 테두리를 끈다. 노드는 남겨 개체 질의·선택은 유지한다.
                let line_visible = line.drawing.border_line.attr & 0x3F != 0;
                let sa = &line.drawing.shape_attr;
                let sx = if sa.original_width > 0 {
                    render_w / hwpunit_to_px(sa.original_width as i32, self.dpi)
                } else {
                    1.0
                };
                let sy = if sa.original_height > 0 {
                    render_h / hwpunit_to_px(sa.original_height as i32, self.dpi)
                } else {
                    1.0
                };

                // 선 없음은 남은 두께·화살촉 정보로 가시 직선이 되지 않는다.
                // 회전된 묶음 자식과 같은 경로 표현을 사용하고 소유·선택 영역은
                // 보존한다. 일반 직선의 최소 두께 fallback까지 내려가지 않는다.
                if line.drawing.border_line.attr & 0x3F == 0
                    && line
                        .connector
                        .as_ref()
                        .is_none_or(|connector| connector.control_points.is_empty())
                {
                    let (start, end) = self.line_endpoints_in_rendering_frame(
                        line,
                        render_x,
                        render_y,
                        sx,
                        sy,
                        matrix_positioned,
                    );
                    let (mut kind, bbox) = affine_line::rendered_line(line, start, end, self.dpi);
                    if let RenderNodeType::Path(path) = &mut kind {
                        path.section_index = Some(section_index);
                        path.para_index = Some(para_index);
                        path.control_index = Some(control_index);
                        path.transform = transform;
                        path.cell_index = cell_index;
                        path.cell_para_index = cell_para_index;
                        path.outer_table_control_index = outer_table_control_index;
                    }
                    parent
                        .children
                        .push(RenderNode::new(tree.next_id(), kind, bbox));
                    return;
                }

                // 연결선: 제어점이 있으면 Path로, 없으면 Line으로 렌더링
                if let Some(ref conn) = line.connector {
                    if !conn.control_points.is_empty() {
                        let line_style = connector_line_style(&line.drawing, conn.link_type);
                        // 제어점으로 경로 생성
                        let mut commands = Vec::new();
                        let (conn_x1, conn_y1) = self.line_point_in_rendering_frame(
                            line,
                            render_x,
                            render_y,
                            sx,
                            sy,
                            matrix_positioned,
                            line.start.x,
                            line.start.y,
                        );
                        let (conn_x2, conn_y2) = self.line_point_in_rendering_frame(
                            line,
                            render_x,
                            render_y,
                            sx,
                            sy,
                            matrix_positioned,
                            line.end.x,
                            line.end.y,
                        );
                        let connector_point_xy =
                            |cp: &crate::model::shape::ConnectorControlPoint| {
                                self.line_point_in_rendering_frame(
                                    line,
                                    render_x,
                                    render_y,
                                    sx,
                                    sy,
                                    matrix_positioned,
                                    cp.x,
                                    cp.y,
                                )
                            };
                        let first_control_is_start = conn
                            .control_points
                            .first()
                            .map(|cp| cp.point_type == 3)
                            .unwrap_or(false);
                        let last_control_is_end = conn
                            .control_points
                            .last()
                            .map(|cp| cp.point_type == 26)
                            .unwrap_or(false);
                        let (path_start_x, path_start_y) = if first_control_is_start {
                            connector_point_xy(&conn.control_points[0])
                        } else {
                            (conn_x1, conn_y1)
                        };
                        let mut path_end_x = conn_x2;
                        let mut path_end_y = conn_y2;
                        commands.push(PathCommand::MoveTo(path_start_x, path_start_y));

                        if conn.link_type.is_arc() && conn.midpoint_axis().is_some() {
                            // 가운데 점이 있는 곡선 연결선: 한/글 인쇄처럼 안쪽 제어점 둘을 모서리로 삼아
                            // 시작점→가운데 점(두 점의 가운데)→끝점을 4분의 1 타원 두 개로 잇는다.
                            // 곡선은 옮긴 가운데 점을 지나고 거기서 가운데 선 방향으로 꺾임 없이 이어진다.
                            let a = connector_point_xy(&conn.control_points[1]);
                            let b = connector_point_xy(&conn.control_points[2]);
                            let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                            let end = (conn_x2, conn_y2);
                            for (from, at, to) in
                                [((path_start_x, path_start_y), a, mid), (mid, b, end)]
                            {
                                commands.push(connector_quarter_ellipse(from, at, to));
                            }
                        } else if conn.link_type.is_arc() {
                            // 곡선 연결선: 제어점(type=2)을 bezier 제어점으로, 나머지는 앵커로 사용
                            let cps = &conn.control_points;
                            let end_x = conn_x2;
                            let end_y = conn_y2;
                            // type=2인 제어점만 추출
                            let ctrl_pts: Vec<(f64, f64)> = cps
                                .iter()
                                .filter(|cp| cp.point_type == 2)
                                .map(connector_point_xy)
                                .collect();
                            match ctrl_pts.len() {
                                // 양 끝 표식만 저장한 곡선에는 그릴 호가 없다.
                                0 if first_control_is_start
                                    && last_control_is_end
                                    && cps.len() == 2 => {}
                                0 => {
                                    // 제어점 없음 → 직선
                                    commands.push(PathCommand::LineTo(end_x, end_y));
                                }
                                1 if first_control_is_start
                                    && last_control_is_end
                                    && cps.len() == 3
                                    && ((cps[1].x == cps[0].x && cps[1].y == cps[2].y)
                                        || (cps[1].y == cps[0].y && cps[1].x == cps[2].x)) =>
                                {
                                    commands.push(connector_quarter_ellipse(
                                        (path_start_x, path_start_y),
                                        ctrl_pts[0],
                                        (end_x, end_y),
                                    ));
                                }
                                1 => {
                                    // 제어점 1개 → quadratic bezier (cubic으로 변환)
                                    let (qx, qy) = ctrl_pts[0];
                                    let (sx0, sy0) = match commands.last() {
                                        Some(PathCommand::MoveTo(x, y)) => (*x, *y),
                                        _ => (render_x, render_y),
                                    };
                                    // Q→C 변환: C = (S + 2*Q)/3, (2*Q + E)/3, E
                                    let cx1 = (sx0 + 2.0 * qx) / 3.0;
                                    let cy1 = (sy0 + 2.0 * qy) / 3.0;
                                    let cx2 = (2.0 * qx + end_x) / 3.0;
                                    let cy2 = (2.0 * qy + end_y) / 3.0;
                                    commands.push(PathCommand::CurveTo(
                                        cx1, cy1, cx2, cy2, end_x, end_y,
                                    ));
                                }
                                2 => {
                                    // 제어점 2개 → cubic bezier
                                    let (cx1, cy1) = ctrl_pts[0];
                                    let (cx2, cy2) = ctrl_pts[1];
                                    commands.push(PathCommand::CurveTo(
                                        cx1, cy1, cx2, cy2, end_x, end_y,
                                    ));
                                }
                                _ => {
                                    // 3개 이상 → 여러 cubic bezier 세그먼트
                                    let mut i = 0;
                                    while i + 1 < ctrl_pts.len() {
                                        let (cx1, cy1) = ctrl_pts[i];
                                        let (cx2, cy2) = ctrl_pts[i + 1];
                                        let (ex, ey) = if i + 2 < ctrl_pts.len() {
                                            (
                                                (cx2 + ctrl_pts[i + 2].0) / 2.0,
                                                (cy2 + ctrl_pts[i + 2].1) / 2.0,
                                            )
                                        } else {
                                            (end_x, end_y)
                                        };
                                        commands
                                            .push(PathCommand::CurveTo(cx1, cy1, cx2, cy2, ex, ey));
                                        i += 2;
                                    }
                                }
                            }
                        } else {
                            for cp in conn.control_points.iter().skip(if first_control_is_start {
                                1
                            } else {
                                0
                            }) {
                                let (cpx, cpy) = connector_point_xy(cp);
                                commands.push(PathCommand::LineTo(cpx, cpy));
                                path_end_x = cpx;
                                path_end_y = cpy;
                            }
                            if !last_control_is_end {
                                commands.push(PathCommand::LineTo(conn_x2, conn_y2));
                                path_end_x = conn_x2;
                                path_end_y = conn_y2;
                            }
                        }

                        // 비표시 연결선도 원본 제어점·선택 끝점을 유지한다.
                        // 직선 fallback으로 바꾸지 않고 획·화살촉만 제외한다.
                        let has_stroke = line_visible && commands.len() > 1;
                        let style = if has_stroke {
                            ShapeStyle {
                                stroke_color: Some(line_style.color),
                                stroke_width: line_style.width,
                                stroke_dash: line_style.dash.clone(),
                                stroke_alpha: line_style.alpha,
                                fill_color: None,
                                ..Default::default()
                            }
                        } else {
                            ShapeStyle::default()
                        };
                        let node_id = tree.next_id();
                        let mut path_node = PathNode::new(commands, style, None);
                        path_node.section_index = Some(section_index);
                        path_node.para_index = Some(para_index);
                        path_node.control_index = Some(control_index);
                        path_node.transform = transform;
                        path_node.cell_index = cell_index;
                        path_node.cell_para_index = cell_para_index;
                        path_node.outer_table_control_index = outer_table_control_index;
                        // 연결선: 시작/끝 좌표 (선 선택 방식용) + 화살표
                        path_node.connector_endpoints =
                            Some((path_start_x, path_start_y, path_end_x, path_end_y));
                        if has_stroke
                            && (line_style.start_arrow != super::super::ArrowStyle::None
                                || line_style.end_arrow != super::super::ArrowStyle::None)
                        {
                            path_node.line_style = Some(line_style);
                        }
                        let mut node = RenderNode::new(
                            node_id,
                            RenderNodeType::Path(path_node),
                            BoundingBox::new(render_x, render_y, render_w, render_h),
                        );
                        node.visible = line_visible;
                        parent.children.push(node);
                    } else {
                        // 제어점 없는 연결선 → 직선으로 렌더링
                        let line_style = connector_line_style(&line.drawing, conn.link_type);
                        let ((x1, y1), (x2, y2)) = self.line_endpoints_in_rendering_frame(
                            line,
                            render_x,
                            render_y,
                            sx,
                            sy,
                            matrix_positioned,
                        );
                        let node_id = tree.next_id();
                        let mut line_node = LineNode::new(x1, y1, x2, y2, line_style);
                        line_node.section_index = Some(section_index);
                        line_node.para_index = Some(para_index);
                        line_node.control_index = Some(control_index);
                        line_node.transform = transform;
                        line_node.cell_index = cell_index;
                        line_node.cell_para_index = cell_para_index;
                        line_node.outer_table_control_index = outer_table_control_index;
                        let mut node = RenderNode::new(
                            node_id,
                            RenderNodeType::Line(line_node),
                            BoundingBox::new(render_x, render_y, render_w, render_h),
                        );
                        node.visible = line_visible;
                        parent.children.push(node);
                    }
                } else {
                    // 일반 직선
                    let line_style = drawing_to_line_style(&line.drawing);
                    let ((x1, y1), (x2, y2)) = self.line_endpoints_in_rendering_frame(
                        line,
                        render_x,
                        render_y,
                        sx,
                        sy,
                        matrix_positioned,
                    );
                    let node_id = tree.next_id();
                    let mut line_node = LineNode::new(x1, y1, x2, y2, line_style);
                    line_node.section_index = Some(section_index);
                    line_node.para_index = Some(para_index);
                    line_node.control_index = Some(control_index);
                    line_node.transform = transform;
                    line_node.cell_index = cell_index;
                    line_node.cell_para_index = cell_para_index;
                    line_node.outer_table_control_index = outer_table_control_index;
                    let mut node = RenderNode::new(
                        node_id,
                        RenderNodeType::Line(line_node),
                        BoundingBox::new(render_x, render_y, render_w, render_h),
                    );
                    node.visible = line_visible;
                    parent.children.push(node);
                }
            }
            ShapeObject::Ellipse(ellipse) => {
                let (style, gradient) = drawing_to_shape_style(&ellipse.drawing, self.dpi);
                let node_id = tree.next_id();
                let mut ell_node = EllipseNode::new(style, gradient);
                ell_node.section_index = Some(section_index);
                ell_node.para_index = Some(para_index);
                ell_node.control_index = Some(control_index);
                ell_node.transform = transform;
                ell_node.cell_index = cell_index;
                ell_node.cell_para_index = cell_para_index;
                ell_node.outer_table_control_index = outer_table_control_index;
                let mut node = RenderNode::new(
                    node_id,
                    RenderNodeType::Ellipse(ell_node),
                    BoundingBox::new(render_x, render_y, render_w, render_h),
                );
                self.add_image_fill_node(
                    tree,
                    &mut node,
                    &ellipse.drawing,
                    render_x,
                    render_y,
                    render_w,
                    render_h,
                    bin_data_content,
                );
                let empty_map = std::collections::HashMap::new();
                self.layout_textbox_content(
                    tree,
                    &mut node,
                    &ellipse.drawing,
                    render_x,
                    render_y,
                    render_w,
                    render_h,
                    section_index,
                    para_index,
                    control_index,
                    styles,
                    bin_data_content,
                    &empty_map,
                    &textbox_parent_path,
                    shape.common().treat_as_char,
                    matrix_positioned,
                    textbox_vpos_origin_hu(shape.common(), matrix_positioned),
                    edit_source,
                );
                parent.children.push(node);
            }
            ShapeObject::Arc(arc) => {
                let (style, gradient) = drawing_to_shape_style(&arc.drawing, self.dpi);
                // 호(Arc) 좌표 계산: center, axis1, axis2를 렌더 좌표로 변환
                let sa = &arc.drawing.shape_attr;
                let sx = if sa.original_width > 0 {
                    render_w / hwpunit_to_px(sa.original_width as i32, self.dpi)
                } else {
                    1.0
                };
                let sy = if sa.original_height > 0 {
                    render_h / hwpunit_to_px(sa.original_height as i32, self.dpi)
                } else {
                    1.0
                };

                let cx = render_x + hwpunit_to_px(arc.center.x, self.dpi) * sx;
                let cy = render_y + hwpunit_to_px(arc.center.y, self.dpi) * sy;
                let ax1 = render_x + hwpunit_to_px(arc.axis1.x, self.dpi) * sx;
                let ay1 = render_y + hwpunit_to_px(arc.axis1.y, self.dpi) * sy;
                let ax2 = render_x + hwpunit_to_px(arc.axis2.x, self.dpi) * sx;
                let ay2 = render_y + hwpunit_to_px(arc.axis2.y, self.dpi) * sy;

                // center→axis 벡터
                let dx1 = ax1 - cx;
                let dy1 = ay1 - cy;
                let dx2 = ax2 - cx;
                let dy2 = ay2 - cy;

                // 타원 반지름을 axis 좌표 기반으로 계산
                // axis1/axis2가 정확히 축 위에 있으면 각각의 축 반지름 사용
                let (ell_rx, ell_ry) = {
                    let r1 = (dx1 * dx1 + dy1 * dy1).sqrt();
                    let r2 = (dx2 * dx2 + dy2 * dy2).sqrt();
                    if r1 > 0.1 && r2 > 0.1 {
                        // axis1, axis2가 직교축 위에 있다면 rx, ry 분리 가능
                        let a1 = dy1.atan2(dx1);
                        let a2 = dy2.atan2(dx2);
                        let a1_abs = a1.abs();
                        let a2_abs = a2.abs();
                        // axis1이 y축 근처(90° 또는 -90°)이고 axis2가 x축 근처(0° 또는 180°)
                        if (a1_abs - std::f64::consts::FRAC_PI_2).abs() < 0.3 && a2_abs < 0.3 {
                            (r2, r1) // axis2→rx, axis1→ry
                        } else if a1_abs < 0.3 && (a2_abs - std::f64::consts::FRAC_PI_2).abs() < 0.3
                        {
                            (r1, r2) // axis1→rx, axis2→ry
                        } else {
                            (r1.max(r2), r1.min(r2))
                        }
                    } else {
                        (render_w / 2.0, render_h / 2.0)
                    }
                };

                // 각도 계산 (SVG 좌표계: Y-down)
                let angle1 = dy1.atan2(dx1);
                let angle2 = dy2.atan2(dx2);

                // axis1→axis2 방향: 반시계 방향(SVG 좌표) = sweep=0
                // 각도 차이로 large_arc 결정
                let mut sweep_angle = angle1 - angle2;
                if sweep_angle < 0.0 {
                    sweep_angle += 2.0 * std::f64::consts::PI;
                }
                let large_arc = sweep_angle > std::f64::consts::PI;

                let mut commands = Vec::new();
                commands.push(PathCommand::MoveTo(ax1, ay1));
                commands.push(PathCommand::ArcTo(
                    ell_rx, ell_ry, 0.0, large_arc, false, ax2, ay2,
                ));

                match arc.arc_type {
                    1 => {
                        // 부채꼴 (Pie/CircularSector): 호 → 중심 → 시작점 → 닫기
                        commands.push(PathCommand::LineTo(cx, cy));
                        commands.push(PathCommand::ClosePath);
                    }
                    2 => {
                        // 활 (Bow/Chord): 호 끝점 → 시작점 직선 → 닫기
                        commands.push(PathCommand::ClosePath);
                    }
                    _ => {
                        // 호 (Arc): 열린 곡선 (닫지 않음)
                    }
                }

                let node_id = tree.next_id();
                let mut path_node = PathNode::new(commands, style, gradient);
                path_node.section_index = Some(section_index);
                path_node.para_index = Some(para_index);
                path_node.control_index = Some(control_index);
                path_node.transform = transform;
                path_node.cell_index = cell_index;
                path_node.cell_para_index = cell_para_index;
                path_node.outer_table_control_index = outer_table_control_index;
                let node = RenderNode::new(
                    node_id,
                    RenderNodeType::Path(path_node),
                    BoundingBox::new(render_x, render_y, render_w, render_h),
                );
                parent.children.push(node);
            }
            ShapeObject::Polygon(poly) => {
                let (style, gradient) = drawing_to_shape_style(&poly.drawing, self.dpi);
                // 꼭짓점 좌표를 PathCommand로 변환 (원본→렌더 스케일링 적용)
                let sa = &poly.drawing.shape_attr;
                // 저장 행렬은 원본 꼭짓점의 최종 변환이다. 독립 도형도 묶음
                // 자식과 같이 한 번만 적용하며 current 크기·회전을 다시 합치지 않는다.
                let source_affine = !matrix_positioned
                    && (sa.has_saved_affine_geometry() || poly.affine_edit_reference.is_some());
                let sx = if sa.original_width > 0 {
                    render_w / hwpunit_to_px(sa.original_width as i32, self.dpi)
                } else {
                    1.0
                };
                let sy = if sa.original_height > 0 {
                    render_h / hwpunit_to_px(sa.original_height as i32, self.dpi)
                } else {
                    1.0
                };
                let (point_x, point_y, sx, sy) = group_point_frame(
                    sa,
                    matrix_positioned,
                    (render_x, render_y),
                    (render_w, render_h),
                    (sx, sy),
                );
                let mut commands = Vec::new();
                let mut path_bounds = (
                    f64::INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::NEG_INFINITY,
                );
                for (i, pt) in poly.points.iter().enumerate() {
                    let (px, py) = if source_affine {
                        let x = f64::from(pt.x);
                        let y = f64::from(pt.y);
                        let unit = self.dpi / crate::renderer::HWPUNIT_PER_INCH;
                        (
                            base_x + (sa.render_sx * x + sa.render_b * y + sa.render_tx) * unit,
                            base_y + (sa.render_c * x + sa.render_sy * y + sa.render_ty) * unit,
                        )
                    } else {
                        (
                            point_x + hwpunit_to_px(pt.x, self.dpi) * sx,
                            point_y + hwpunit_to_px(pt.y, self.dpi) * sy,
                        )
                    };
                    path_bounds.0 = path_bounds.0.min(px);
                    path_bounds.1 = path_bounds.1.min(py);
                    path_bounds.2 = path_bounds.2.max(px);
                    path_bounds.3 = path_bounds.3.max(py);
                    if i == 0 {
                        commands.push(PathCommand::MoveTo(px, py));
                    } else {
                        commands.push(PathCommand::LineTo(px, py));
                    }
                }
                // 첫 점과 끝 점이 같으면 닫힌 다각형, 다르면 열린 폴리라인
                if poly.points.len() >= 3 {
                    let first = &poly.points[0];
                    let last = &poly.points[poly.points.len() - 1];
                    if first.x == last.x && first.y == last.y {
                        commands.push(PathCommand::ClosePath);
                    }
                }
                // 변환된 꼭짓점과 hit-test 상자는 같은 최종 경계를 소비한다.
                let (paint_x, paint_y, paint_w, paint_h) =
                    if source_affine && !poly.points.is_empty() {
                        (
                            path_bounds.0,
                            path_bounds.1,
                            path_bounds.2 - path_bounds.0,
                            path_bounds.3 - path_bounds.1,
                        )
                    } else {
                        (render_x, render_y, render_w, render_h)
                    };
                let node_id = tree.next_id();
                let mut path_node = PathNode::new(commands, style, gradient);
                path_stroke_arrows::publish(&mut path_node, &poly.drawing);
                path_node.section_index = Some(section_index);
                path_node.para_index = Some(para_index);
                path_node.control_index = Some(control_index);
                path_node.transform = if source_affine {
                    ShapeTransform::default()
                } else {
                    transform
                };
                path_node.cell_index = cell_index;
                path_node.cell_para_index = cell_para_index;
                path_node.outer_table_control_index = outer_table_control_index;
                let mut node = RenderNode::new(
                    node_id,
                    RenderNodeType::Path(path_node),
                    BoundingBox::new(paint_x, paint_y, paint_w, paint_h),
                );
                self.add_image_fill_node(
                    tree,
                    &mut node,
                    &poly.drawing,
                    paint_x,
                    paint_y,
                    paint_w,
                    paint_h,
                    bin_data_content,
                );
                let empty_map = std::collections::HashMap::new();
                self.layout_textbox_content(
                    tree,
                    &mut node,
                    &poly.drawing,
                    base_x,
                    base_y,
                    w,
                    h,
                    section_index,
                    para_index,
                    control_index,
                    styles,
                    bin_data_content,
                    &empty_map,
                    &textbox_parent_path,
                    shape.common().treat_as_char,
                    matrix_positioned,
                    textbox_vpos_origin_hu(shape.common(), matrix_positioned),
                    edit_source,
                );
                parent.children.push(node);
            }
            ShapeObject::Curve(curve) => {
                let (style, gradient) = drawing_to_shape_style(&curve.drawing, self.dpi);
                let sa = &curve.drawing.shape_attr;
                let sx = if sa.original_width > 0 {
                    render_w / hwpunit_to_px(sa.original_width as i32, self.dpi)
                } else {
                    1.0
                };
                let sy = if sa.original_height > 0 {
                    render_h / hwpunit_to_px(sa.original_height as i32, self.dpi)
                } else {
                    1.0
                };
                let (point_x, point_y, sx, sy) = group_point_frame(
                    sa,
                    matrix_positioned,
                    (render_x, render_y),
                    (render_w, render_h),
                    (sx, sy),
                );
                let commands = self.curve_to_path_commands_scaled(curve, point_x, point_y, sx, sy);
                let node_id = tree.next_id();
                let mut path_node = PathNode::new(commands, style, gradient);
                path_stroke_arrows::publish(&mut path_node, &curve.drawing);
                path_node.section_index = Some(section_index);
                path_node.para_index = Some(para_index);
                path_node.control_index = Some(control_index);
                path_node.transform = transform;
                path_node.cell_index = cell_index;
                path_node.cell_para_index = cell_para_index;
                path_node.outer_table_control_index = outer_table_control_index;
                let mut node = RenderNode::new(
                    node_id,
                    RenderNodeType::Path(path_node),
                    BoundingBox::new(render_x, render_y, render_w, render_h),
                );
                self.add_image_fill_node(
                    tree,
                    &mut node,
                    &curve.drawing,
                    render_x,
                    render_y,
                    render_w,
                    render_h,
                    bin_data_content,
                );
                let empty_map = std::collections::HashMap::new();
                self.layout_textbox_content(
                    tree,
                    &mut node,
                    &curve.drawing,
                    base_x,
                    base_y,
                    w,
                    h,
                    section_index,
                    para_index,
                    control_index,
                    styles,
                    bin_data_content,
                    &empty_map,
                    &textbox_parent_path,
                    shape.common().treat_as_char,
                    matrix_positioned,
                    textbox_vpos_origin_hu(shape.common(), matrix_positioned),
                    edit_source,
                );
                parent.children.push(node);
            }
            ShapeObject::Group(group) => {
                // 묶음 개체: Group 컨테이너 노드로 감싸서 hittest 시 하나의 개체로 선택되도록 함
                let group_id = tree.next_id();
                let group_origin = inherited_group_origin.unwrap_or({
                    if group.shape_attr.group_level == 0 {
                        (base_x, base_y)
                    } else {
                        (0.0, 0.0)
                    }
                });
                let mut group_node = RenderNode::new(
                    group_id,
                    RenderNodeType::Group(GroupNode {
                        paint_transform: None,
                        section_index: Some(section_index),
                        para_index: Some(para_index),
                        control_index: Some(control_index),
                        cell_context: control_cell_context(&textbox_parent_path, para_index),
                    }),
                    BoundingBox::new(base_x, base_y, w, h),
                );
                let mut textbox_offset = 0;
                for child in &group.children {
                    let first_child = group_node.children.len();
                    let sa = child.shape_attr();
                    let has_rotation = sa.render_b.abs() > 1e-6 || sa.render_c.abs() > 1e-6;

                    if has_rotation {
                        self.layout_group_child_affine(
                            tree,
                            &mut group_node,
                            child,
                            group_origin.0,
                            group_origin.1,
                            sa,
                            section_index,
                            para_index,
                            control_index,
                            styles,
                            bin_data_content,
                            parent_cell_path,
                        );
                    } else {
                        // render_tx/ty와 render_sx/sy에는 top-level group 로컬 좌표계
                        // 안에서 그룹 스케일/이동/flip이 합성되어 있다. top-level group
                        // anchor만 더하고, nested group bbox는 다시 더하지 않는다. 음수
                        // scale이면 tx는 오른쪽/아래쪽 모서리일 수 있으므로 두 변환
                        // 모서리의 min/max로 실제 bbox를 만든다.
                        let x0 = sa.render_tx;
                        let y0 = sa.render_ty;
                        let x1 = sa.render_tx + sa.original_width as f64 * sa.render_sx;
                        let y1 = sa.render_ty + sa.original_height as f64 * sa.render_sy;
                        let child_x = group_origin.0 + hwpunit_to_px(x0.min(x1) as i32, self.dpi);
                        let child_y = group_origin.1 + hwpunit_to_px(y0.min(y1) as i32, self.dpi);
                        let child_w = hwpunit_to_px((x1 - x0).abs() as i32, self.dpi);
                        let child_h = hwpunit_to_px((y1 - y0).abs() as i32, self.dpi);
                        let empty_map = std::collections::HashMap::new();
                        self.layout_shape_object_with_group_origin(
                            tree,
                            &mut group_node,
                            child,
                            child_x,
                            child_y,
                            child_w,
                            child_h,
                            section_index,
                            para_index,
                            control_index,
                            styles,
                            bin_data_content,
                            &empty_map,
                            parent_cell_path,
                            table_cell_ref, // [Task #1138] 그룹 자식 — 부모와 같은 셀 컨텍스트
                            true,
                            Some(group_origin),
                            None,
                        );
                    }
                    if textbox_offset > 0 {
                        // 묶음 단계는 글상자 경로(표 셀 안 묶음이면 그 셀 단계 뒤)의 끝에 붙는다.
                        for rendered in &mut group_node.children[first_child..] {
                            offset_group_textbox_sources(
                                rendered,
                                textbox_parent_path.len(),
                                textbox_offset,
                            );
                        }
                    }
                    textbox_offset += child.textbox_shape_count();
                }
                if let Some(frame) = collapsed_group_frame(group, &group_node) {
                    if let RenderNodeType::Group(rendered) = &mut group_node.node_type {
                        rendered.paint_transform = Some(frame);
                    }
                }
                parent.children.push(group_node);
            }
            ShapeObject::Picture(pic) => {
                // 그룹 내 그림: common이 비어있으므로 w, h(shape_attr 기반)를 직접 사용
                let bin_data_id = pic.image_attr.bin_data_id;
                let image_data = find_bin_data_bytes(bin_data_content, bin_data_id);
                // [#5568] 그림 자르기(crop)를 본문 경로와 동일하게 싣는다. 묶음은
                // 원본 하나를 imgClip 띠로 나눠 쓰는 문서가 있어(같은 bin_data 를
                // 자식마다 다른 영역으로), 빠뜨리면 원본 전체가 대상 상자에
                // 압착된다(비율 파괴). 렌더러의 crop 분기는 이 두 필드만 소비한다.
                let crop = pic.render_crop_rect();
                let original_size_hu = pic.crop_reference_size();
                let img_id = tree.next_id();
                let img_node = RenderNode::new(
                    img_id,
                    RenderNodeType::Image(ImageNode {
                        transform,
                        crop,
                        original_size_hu,
                        soft_edge_radius_hu: pic.effects.soft_edge_radius,
                        outer_shadow: pic.outer_shadow(),
                        effect: pic.image_attr.effect,
                        brightness: pic.image_attr.brightness,
                        contrast: pic.image_attr.contrast,
                        opacity: pic.image_attr.opacity(),
                        text_wrap: Some(pic.common.text_wrap),
                        external_path: pic.image_attr.external_path.clone(),
                        ..ImageNode::new(bin_data_id, image_data)
                    }),
                    BoundingBox::new(render_x, render_y, render_w, render_h),
                );
                self.append_picture_image_node(tree, parent, pic, img_node);
            }
            ShapeObject::Chart(chart) => {
                // Task #195: 차트 placeholder (점선 테두리 + "차트" 라벨)
                let _chart = chart;
                let node_id = tree.next_id();
                let node = RenderNode::new(
                    node_id,
                    RenderNodeType::Placeholder(
                        crate::renderer::render_tree::PlaceholderNode::new(
                            0xFFE8F0FE,
                            0xFF4A90E2,
                            "차트 (Chart)".to_string(),
                        ),
                    ),
                    BoundingBox::new(render_x, render_y, render_w, render_h),
                );
                parent.children.push(node);
            }
            ShapeObject::Ole(ole) => {
                // Task #195 단계 8: BinData에서 OOXML 차트 시도 → 성공 시 네이티브 SVG 렌더
                // [#4694] 표 셀은 parent_cell_path 가 아니라 table_cell_ref 로 온다(#1138).
                // ole 노드의 컨테이너 문맥 방출용으로 한 경로에 합친다 — 상위 경로 뒤에 셀 항목.
                let ole_container_path: Vec<CellPathEntry> = {
                    let mut p = parent_cell_path.to_vec();
                    if let Some((cell_idx, cell_para_idx, outer_ctrl)) = table_cell_ref {
                        p.push(CellPathEntry {
                            control_index: outer_ctrl,
                            cell_index: cell_idx,
                            cell_para_index: cell_para_idx,
                            text_direction: 0,
                        });
                    }
                    p
                };
                let mut rendered = false;
                // [#5582] legacy 차트 `Contents` 파싱 실패는 최종 판정이 아니라 폴백
                // 사유다 — 라벨만 기억하고 EMF/WMF/네이티브 이미지/hmapsi 폴백을
                // 계속 시도한다. 전부 실패했을 때만 이 라벨로 자리표시를 그린다.
                let mut chart_error_label: Option<String> = None;
                // [#2550] 상한 로드 1회 — 이하 분기가 같은 바이트를 공유한다 (기존 3중
                // 해제 제거 겸). 상한 초과는 아래 placeholder 폴백으로 접힌다.
                if let Some((content, ole_bytes)) =
                    find_bin_data(bin_data_content, ole.bin_data_id as u16).and_then(|content| {
                        content
                            .data
                            .load_limited(crate::model::bin_data::MAX_BIN_DATA_BYTES)
                            .map(|bytes| (content, bytes))
                    })
                {
                    // HWPX에서 주입된 OOXML 차트 XML 직접 경로 (CFB 컨테이너 없음)
                    if content.extension == "ooxml_chart" {
                        if let Some(mut chart) = crate::ooxml_chart::OoxmlChart::parse(&ole_bytes) {
                            if let Some(fallback) = ole.chart_switch_fallback.as_ref() {
                                if let Some(fallback_bytes) =
                                    find_bin_data(bin_data_content, fallback.bin_data_id as u16)
                                        .and_then(|item| {
                                            item.data.load_limited(
                                                crate::model::bin_data::MAX_BIN_DATA_BYTES,
                                            )
                                        })
                                {
                                    if let Some(container) =
                                        crate::parser::ole_container::parse_ole_container(
                                            &fallback_bytes,
                                        )
                                    {
                                        if chart.color_index == Some(-1)
                                            && container.ooxml_chart.as_deref().is_some_and(
                                                |saved| {
                                                    crate::ole_chart::preview_palette_matches_chart(
                                                        &ole_bytes, saved,
                                                    )
                                                },
                                            )
                                        {
                                            if let (Some(contents), Some(preview)) = (
                                                container.raw_contents.as_deref(),
                                                container.preview_emf.as_deref(),
                                            ) {
                                                crate::ole_chart::apply_preview_palette(
                                                    &mut chart, contents, preview, render_w,
                                                    render_h,
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            let svg_fragment = crate::ole_chart::render_ooxml_chart(
                                &chart,
                                [render_x, render_y, render_w, render_h],
                            );
                            push_ole_raw_svg_render_node(
                                tree,
                                parent,
                                BoundingBox::new(render_x, render_y, render_w, render_h),
                                svg_fragment,
                                section_index,
                                para_index,
                                control_index,
                                &ole_container_path,
                            );
                            rendered = true;
                        }
                    }
                    if !rendered {
                        if let Some(container) =
                            crate::parser::ole_container::parse_ole_container(&ole_bytes)
                        {
                            if let Some(ooxml_bytes) = container.ooxml_chart.as_ref() {
                                if let Some(mut chart) =
                                    crate::ooxml_chart::OoxmlChart::parse(ooxml_bytes)
                                {
                                    if let (Some(contents), Some(preview)) = (
                                        container.raw_contents.as_deref(),
                                        container.preview_emf.as_deref(),
                                    ) {
                                        crate::ole_chart::apply_preview_palette(
                                            &mut chart, contents, preview, render_w, render_h,
                                        );
                                    }
                                    let svg_fragment = crate::ole_chart::render_ooxml_chart(
                                        &chart,
                                        [render_x, render_y, render_w, render_h],
                                    );
                                    push_ole_raw_svg_render_node(
                                        tree,
                                        parent,
                                        BoundingBox::new(render_x, render_y, render_w, render_h),
                                        svg_fragment,
                                        section_index,
                                        para_index,
                                        control_index,
                                        &ole_container_path,
                                    );
                                    if self.profile.get().hwp5_stored_pagination_layout()
                                        && !self.profile.get().session_edited()
                                        && container.raw_contents.as_deref().is_some_and(|contents| {
                                            crate::ole_chart::saved_presentation_matches_chart_data(contents, &chart)
                                        })
                                    {
                                        // OLE 서버가 저장한 장치 비트맵에는 현재 개체 크기에서의
                                        // 실제 축과 값 레이블 배치가 들어 있다.
                                        if let Some(RenderNode {
                                            node_type: RenderNodeType::RawSvg(raw),
                                            ..
                                        }) = parent.children.last_mut()
                                        {
                                            let scale = crate::renderer::DEFAULT_DPI / self.dpi;
                                            raw.print_emf_source = container
                                                .preview_emf
                                                .as_deref()
                                                .filter(|bytes| {
                                                    crate::emf::saved_ole_bitmap_covers_frame(
                                                        bytes,
                                                        render_w * scale,
                                                        render_h * scale,
                                                    )
                                                })
                                                .map(|bytes| crate::emf::EmfReplaySource {
                                                    data: std::sync::Arc::from(bytes),
                                                    render_rect: (
                                                        render_x as f32,
                                                        render_y as f32,
                                                        render_w as f32,
                                                        render_h as f32,
                                                    ),
                                                    wmf_window_width: None,
                                                });
                                        }
                                    }
                                    rendered = true;
                                }
                            }

                            // 빈 옛 수식은 그릴 내용이 없는 유효한 개체다. 일반 차트의
                            // 해석 오류로 표시하지 않고 OLE의 선택 주소와 크기는 유지한다.
                            if !rendered
                                && container
                                    .raw_contents
                                    .as_deref()
                                    .and_then(
                                        crate::parser::ole_container::read_equation_contents_script,
                                    )
                                    .is_some_and(|script| script.trim().is_empty())
                            {
                                push_ole_raw_svg_render_node(
                                    tree,
                                    parent,
                                    BoundingBox::new(render_x, render_y, render_w, render_h),
                                    "<g/>".to_string(),
                                    section_index,
                                    para_index,
                                    control_index,
                                    &ole_container_path,
                                );
                                rendered = true;
                            }

                            // #1251: 레거시 HWP 차트의 Contents 스트림을 읽는다.
                            if !rendered {
                                if let Some(raw_contents) = container.raw_contents.as_ref() {
                                    match crate::ole_chart::parse_ole_chart_contents(raw_contents) {
                                        Ok(ole_chart) => {
                                            let svg_fragment =
                                                crate::ole_chart::render_ole_chart_svg_fragment_with_contents(
                                                    &ole_chart,
                                                    raw_contents,
                                                    [render_x, render_y, render_w, render_h],
                                                    ole.bin_data_id,
                                                );
                                            push_ole_raw_svg_render_node(
                                                tree,
                                                parent,
                                                BoundingBox::new(
                                                    render_x, render_y, render_w, render_h,
                                                ),
                                                svg_fragment,
                                                section_index,
                                                para_index,
                                                control_index,
                                                &ole_container_path,
                                            );
                                            rendered = true;
                                        }
                                        Err(error) => {
                                            // [#5582] 종전에는 여기서 자리표시를 그리고
                                            // 끝냈다 — `Contents` 를 가진 차트 아닌
                                            // 일반 OLE 가 갖고 있는 EMF/WMF 미리보기에
                                            // 도달하지 못해 개체가 화면에서 사라졌다
                                            // (36494613 실측: 개체 2개 자리표시 →
                                            // EMF 렌더 복원). 폴백 사유로 강등한다.
                                            chart_error_label = Some(ole_chart_fallback_label(
                                                error.stable_message(),
                                                ole.bin_data_id,
                                            ));
                                        }
                                    }
                                }
                            }

                            // Task #195 단계 14: OOXML 차트 부재 시 EMF 네이티브 SVG 폴백
                            if !rendered {
                                if let Some(emf_bytes) = container.preview_emf.as_ref() {
                                    let render_rect = (
                                        render_x as f32,
                                        render_y as f32,
                                        render_w as f32,
                                        render_h as f32,
                                    );
                                    if let Ok(svg_fragment) =
                                        crate::emf::convert_to_svg(emf_bytes, render_rect)
                                    {
                                        push_ole_raw_svg_render_node(
                                            tree,
                                            parent,
                                            BoundingBox::new(
                                                render_x, render_y, render_w, render_h,
                                            ),
                                            svg_fragment,
                                            section_index,
                                            para_index,
                                            control_index,
                                            &ole_container_path,
                                        );
                                        if let Some(node) = parent.children.last_mut() {
                                            if let RenderNodeType::RawSvg(raw) = &mut node.node_type
                                            {
                                                // 엑셀 개체의 WMF 내장 프레젠테이션은
                                                // 한컴 PDF에서 원본 장치 폭 그대로 벡터로 출력한다.
                                                raw.print_reference_emf = container
                                                    .preview_wmf
                                                    .is_some()
                                                    && crate::parser::ole_container::ole_root_clsid(
                                                        &ole_bytes,
                                                    )
                                                    .is_some_and(crate::parser::ole_container::is_excel_clsid);
                                                raw.emf_source =
                                                    Some(crate::emf::EmfReplaySource {
                                                        data: std::sync::Arc::from(
                                                            emf_bytes.as_slice(),
                                                        ),
                                                        render_rect,
                                                        wmf_window_width: container
                                                            .preview_wmf
                                                            .as_deref()
                                                            .and_then(crate::parser::ole_container::wmf_window_width),
                                                    });
                                            }
                                        }
                                        rendered = true;
                                    }
                                }
                            }

                            // [#3363] EMF 부재 시 WMF 프레젠테이션 폴백 — HWP3 내장
                            // OLE(글맵시 등)의 OlePres000 은 표준 WMF 다. 기존 WMF
                            // 그림 경로와 동일하게 SVG 로 변환해 data URI 로 배치한다.
                            if !rendered {
                                if let Some(wmf_bytes) = container.preview_wmf.as_ref() {
                                    if let Some(svg_bytes) =
                                        crate::renderer::image_resolver::convert_ole_wmf_to_svg(
                                            wmf_bytes,
                                            f64::from(render_w),
                                            f64::from(render_h),
                                        )
                                    {
                                        use base64::Engine;
                                        let b64 = base64::engine::general_purpose::STANDARD
                                            .encode(&svg_bytes);
                                        let href = format!("data:image/svg+xml;base64,{}", b64);
                                        // OLE의 목적 extent는 WMF 창을 가로·세로 독립 환산한다.
                                        let svg_fragment = format!(
                                            "<image x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" preserveAspectRatio=\"none\" xlink:href=\"{}\" href=\"{}\"/>",
                                            render_x, render_y, render_w, render_h, href, href
                                        );
                                        push_ole_raw_svg_render_node(
                                            tree,
                                            parent,
                                            BoundingBox::new(
                                                render_x, render_y, render_w, render_h,
                                            ),
                                            svg_fragment,
                                            section_index,
                                            para_index,
                                            control_index,
                                            &ole_container_path,
                                        );
                                        rendered = true;
                                    }
                                }
                            }

                            // 네이티브 임베딩 이미지(BMP/PNG/JPEG/GIF) 폴백
                            if !rendered {
                                if let Some((kind, bytes)) = container.native_image.as_ref() {
                                    use base64::Engine;
                                    // BMP → PNG 재인코딩 (SVG <image>는 data:image/bmp 미지원)
                                    let (render_bytes, render_mime): (
                                        std::borrow::Cow<[u8]>,
                                        &str,
                                    ) = if kind.mime() == "image/bmp" {
                                        match crate::renderer::svg::bmp_bytes_to_png_bytes(bytes) {
                                            Some(png) => {
                                                (std::borrow::Cow::Owned(png), "image/png")
                                            }
                                            None => (
                                                std::borrow::Cow::Borrowed(bytes.as_slice()),
                                                kind.mime(),
                                            ),
                                        }
                                    } else {
                                        (std::borrow::Cow::Borrowed(bytes.as_slice()), kind.mime())
                                    };
                                    let b64 = base64::engine::general_purpose::STANDARD
                                        .encode(&*render_bytes);
                                    let href = format!("data:{};base64,{}", render_mime, b64);
                                    // 비트맵 표현도 메타파일처럼 OLE extent 전체를 채운다.
                                    let svg_fragment = format!(
                                    "<image x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" preserveAspectRatio=\"none\" xlink:href=\"{}\" href=\"{}\"/>",
                                    render_x, render_y, render_w, render_h, href, href
                                );
                                    push_ole_raw_svg_render_node(
                                        tree,
                                        parent,
                                        BoundingBox::new(render_x, render_y, render_w, render_h),
                                        svg_fragment,
                                        section_index,
                                        para_index,
                                        control_index,
                                        &ole_container_path,
                                    );
                                    rendered = true;
                                }
                            }

                            // [#5725] 미리보기 없는 한글 수식 OLE — `Contents` 봉투의
                            // 수식 스크립트를 기존 수식 렌더러(Control::Equation 경로와
                            // 동일)로 그린다. 코퍼스의 수식 OLE `OlePres000` 은 전부
                            // 28바이트 스텁이라 미리보기 폴백으로는 그릴 것이 없다 —
                            // 스크립트가 유일한 출처다 (10k 실측 8문서/39개체).
                            if !rendered {
                                if let Some(script) = container.raw_contents.as_deref().and_then(
                                    crate::parser::ole_container::parse_equation_contents_script,
                                ) {
                                    let tokens =
                                        super::super::equation::document_script::tokenize_legacy_ole(&script);
                                    let ast =
                                        super::super::equation::parser::EqParser::for_document(
                                            tokens,
                                        )
                                        .parse();
                                    // 옛 수식 Contents의 16px 논리 격자를 먼저
                                    // 배치한 뒤 원본 OLE extent에 X/Y를 각각 투영한다.
                                    let layout_box =
                                        super::super::equation::layout::EqLayout::for_legacy_ole()
                                            .layout(&ast);
                                    let font_size_px = layout_box.font_size;
                                    let logical_width = layout_box.width;
                                    let logical_height = layout_box.height;
                                    let color_str =
                                        super::super::equation::svg_render::eq_color_to_svg(0);
                                    let svg_content =
                                        super::super::equation::svg_render::render_equation_svg(
                                            &layout_box,
                                            &color_str,
                                            font_size_px,
                                        );
                                    let eq_node = RenderNode::new(
                                        tree.next_id(),
                                        RenderNodeType::Equation(EquationNode {
                                            svg_content: svg_content.into(),
                                            layout_box: std::sync::Arc::new(layout_box),
                                            color_str,
                                            color: 0,
                                            script,
                                            font_size: font_size_px,
                                            section_index: Some(section_index),
                                            para_index: Some(para_index),
                                            control_index: Some(control_index),
                                            cell_index: table_cell_ref.map(|(c, _, _)| c),
                                            cell_para_index: table_cell_ref.map(|(_, p, _)| p),
                                            note_ref: None,
                                        }),
                                        BoundingBox::new(
                                            render_x,
                                            render_y,
                                            logical_width,
                                            logical_height,
                                        ),
                                    );
                                    let scale_x = render_w / logical_width.max(1.0);
                                    let scale_y = render_h / logical_height.max(1.0);
                                    let mut frame = RenderNode::new(
                                        tree.next_id(),
                                        RenderNodeType::Group(GroupNode {
                                            paint_transform: Some([
                                                scale_x,
                                                0.0,
                                                0.0,
                                                scale_y,
                                                render_x * (1.0 - scale_x),
                                                render_y * (1.0 - scale_y),
                                            ]),
                                            section_index: Some(section_index),
                                            para_index: Some(para_index),
                                            control_index: Some(control_index),
                                            cell_context: control_cell_context(
                                                &ole_container_path,
                                                para_index,
                                            ),
                                        }),
                                        BoundingBox::new(render_x, render_y, render_w, render_h),
                                    );
                                    frame.children.push(eq_node);
                                    parent.children.push(frame);
                                    rendered = true;
                                }
                            }

                            // [#5724] 미리보기 없는 그림(메타파일/비트맵) OLE —
                            // `CONTENTS` 가 곧 그림이다 (CompObj UserType=`그림 (메타
                            // 파일)`, ProgID=StaticMetafile 실측). 미리보기가 있으면 위
                            // EMF/WMF 폴백이 이미 소비했으므로, 이 갈래는 미리보기가
                            // 아예 없는 잔여만 구제한다 (10k 실측 WMF 8문서/11개체 +
                            // BMP 1문서/2개체). 기존 WMF 재생기가 placeable 헤더까지
                            // 자체 처리한다.
                            if !rendered {
                                if let Some(raw) = container.raw_contents.as_deref() {
                                    if crate::parser::ole_container::raw_contents_is_wmf(raw) {
                                        if let Some(svg_bytes) =
                                            crate::renderer::image_resolver::convert_ole_wmf_to_svg(
                                                raw,
                                                f64::from(render_w),
                                                f64::from(render_h),
                                            )
                                        {
                                            use base64::Engine;
                                            let b64 = base64::engine::general_purpose::STANDARD
                                                .encode(&svg_bytes);
                                            let href = format!("data:image/svg+xml;base64,{}", b64);
                                            // OLE의 목적 extent는 WMF 창을 가로·세로 독립 환산한다.
                                            let svg_fragment = format!(
                                                "<image x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" preserveAspectRatio=\"none\" xlink:href=\"{}\" href=\"{}\"/>",
                                                render_x, render_y, render_w, render_h, href, href
                                            );
                                            push_ole_raw_svg_render_node(
                                                tree,
                                                parent,
                                                BoundingBox::new(
                                                    render_x, render_y, render_w, render_h,
                                                ),
                                                svg_fragment,
                                                section_index,
                                                para_index,
                                                control_index,
                                                &ole_container_path,
                                            );
                                            rendered = true;
                                        }
                                    } else if let Some(contents_emf) =
                                        crate::parser::ole_container::contents_emf_payload(raw)
                                    {
                                        let render_rect = (
                                            render_x as f32,
                                            render_y as f32,
                                            render_w as f32,
                                            render_h as f32,
                                        );
                                        if let Ok(svg_fragment) =
                                            crate::emf::convert_to_svg(contents_emf, render_rect)
                                        {
                                            push_ole_raw_svg_render_node(
                                                tree,
                                                parent,
                                                BoundingBox::new(
                                                    render_x, render_y, render_w, render_h,
                                                ),
                                                svg_fragment,
                                                section_index,
                                                para_index,
                                                control_index,
                                                &ole_container_path,
                                            );
                                            if let Some(node) = parent.children.last_mut() {
                                                if let RenderNodeType::RawSvg(raw) =
                                                    &mut node.node_type
                                                {
                                                    raw.emf_source =
                                                        Some(crate::emf::EmfReplaySource {
                                                            data: std::sync::Arc::from(
                                                                contents_emf,
                                                            ),
                                                            render_rect,
                                                            wmf_window_width: None,
                                                        });
                                                }
                                            }
                                            rendered = true;
                                        }
                                    } else if let Some((kind, bytes)) =
                                        crate::parser::ole_container::detect_native_image(raw)
                                    {
                                        use base64::Engine;
                                        // BMP → PNG 재인코딩 (SVG <image>는 data:image/bmp 미지원)
                                        let (render_bytes, render_mime): (
                                            std::borrow::Cow<[u8]>,
                                            &str,
                                        ) = if kind.mime() == "image/bmp" {
                                            match crate::renderer::svg::bmp_bytes_to_png_bytes(
                                                &bytes,
                                            ) {
                                                Some(png) => {
                                                    (std::borrow::Cow::Owned(png), "image/png")
                                                }
                                                None => (
                                                    std::borrow::Cow::Borrowed(bytes.as_slice()),
                                                    kind.mime(),
                                                ),
                                            }
                                        } else {
                                            (
                                                std::borrow::Cow::Borrowed(bytes.as_slice()),
                                                kind.mime(),
                                            )
                                        };
                                        let b64 = base64::engine::general_purpose::STANDARD
                                            .encode(&*render_bytes);
                                        let href = format!("data:{};base64,{}", render_mime, b64);
                                        let svg_fragment = format!(
                                            "<image x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" preserveAspectRatio=\"none\" xlink:href=\"{}\" href=\"{}\"/>",
                                            render_x, render_y, render_w, render_h, href, href
                                        );
                                        push_ole_raw_svg_render_node(
                                            tree,
                                            parent,
                                            BoundingBox::new(
                                                render_x, render_y, render_w, render_h,
                                            ),
                                            svg_fragment,
                                            section_index,
                                            para_index,
                                            control_index,
                                            &ole_container_path,
                                        );
                                        rendered = true;
                                    }
                                }
                            }
                        }
                        if !rendered
                            && self.push_hwpx_hmapsi_preview_clip_node(
                                tree,
                                parent,
                                BoundingBox::new(render_x, render_y, render_w, render_h),
                                &ole_bytes,
                                section_index,
                                para_index,
                                control_index,
                                &ole_container_path,
                            )
                        {
                            rendered = true;
                        }
                    } // !rendered (CFB path)
                }

                if !rendered {
                    // [#5582] 차트 `Contents` 파싱이 실패했고 다른 미리보기 폴백도
                    // 전부 실패한 경우엔 그 사유 라벨(종전 색)을 쓴다.
                    //
                    // [#5882] 사유 라벨 없는 회색 자리표시("OLE 개체 (BinData #N)")는
                    // 문서에 없던 이물이다 — 그릴 내용이 원본에 없는 OLE(빈 CFB 등)에 대해
                    // 한글은 빈 자리로 둔다. 진단이 필요할 때만 RHWP_DIAG_OLE_PLACEHOLDER
                    // 로 렌더 트리에 넣는다.
                    let draw_placeholder = chart_error_label.is_some()
                        || std::env::var_os("RHWP_DIAG_OLE_PLACEHOLDER").is_some();
                    if draw_placeholder {
                        let (bg, fg, label) = match chart_error_label {
                            Some(label) => (0xFFFFF4E5, 0xFFB45F06, label),
                            None => (
                                0xFFF0F0F0,
                                0xFF707070,
                                format!("OLE 개체 (BinData #{})", ole.bin_data_id),
                            ),
                        };
                        push_ole_placeholder_render_node(
                            tree,
                            parent,
                            BoundingBox::new(render_x, render_y, render_w, render_h),
                            bg,
                            fg,
                            label,
                            section_index,
                            para_index,
                            control_index,
                            &ole_container_path,
                        );
                    }
                } else if ole.raw_tag_data.len() >= 26
                    && ole.drawing.border_line.attr & 0x3F != 0
                    && parent
                        .children
                        .last()
                        .is_some_and(|node| matches!(node.node_type, RenderNodeType::RawSvg(_)))
                {
                    // 프레젠테이션 자체의 안쪽 선과 OLE 레코드의 바깥 선을 각각 그린다.
                    let border = crate::model::shape::DrawingObjAttr {
                        border_line: ole.drawing.border_line,
                        ..Default::default()
                    };
                    let (style, _) = drawing_to_shape_style(&border, self.dpi);
                    parent.children.push(RenderNode::new(
                        tree.next_id(),
                        RenderNodeType::Rectangle(RectangleNode::new(0.0, style, None)),
                        BoundingBox::new(render_x, render_y, render_w, render_h),
                    ));
                }
            }
        }
    }

    /// 도형의 이미지 채우기를 자식 이미지 노드로 추가한다.
    pub(crate) fn add_image_fill_node(
        &self,
        tree: &mut PageLayoutContext,
        parent: &mut RenderNode,
        drawing: &crate::model::shape::DrawingObjAttr,
        base_x: f64,
        base_y: f64,
        w: f64,
        h: f64,
        bin_data_content: &[BinDataContent],
    ) {
        use crate::model::style::FillType;
        if drawing.fill.fill_type == FillType::Image {
            if let Some(ref img_fill) = drawing.fill.image {
                let bin_data_id = img_fill.bin_data_id;
                let image_data = find_bin_data_bytes(bin_data_content, bin_data_id);
                // [#8575] 배치 모드(가운데로·왼쪽 아래로 등)의 그림 크기는 그림 자체의
                // 픽셀 크기(1px = 1/96in, 그림의 DPI 정보는 쓰지 않음)를 축마다 도형
                // 상자로 줄인 값이다. 도형의 원래 크기·배율과는 무관하다 — 한/글 2020
                // Print 로 확인(`samples/issue8575/shape_image_fill.hwpx` 사례 A~F).
                // 바둑판·크기에 맞추어 등 나머지 모드는 종전 값을 유지한다.
                let placement_size = is_placement_fill_mode(img_fill.fill_mode)
                    .then(|| {
                        image_data
                            .as_deref()
                            .and_then(crate::renderer::svg::parse_image_dimensions)
                    })
                    .flatten()
                    .filter(|(nw, nh)| *nw > 0 && *nh > 0)
                    .map(|(nw, nh)| {
                        let scale = self.dpi / 96.0;
                        ((nw as f64 * scale).min(w), (nh as f64 * scale).min(h))
                    });
                // 이미지 원본 크기: shape_attr의 original_width/height (HWPUNIT)
                let original_size = placement_size.or_else(|| {
                    let ow = drawing.shape_attr.original_width;
                    let oh = drawing.shape_attr.original_height;
                    if ow > 0 && oh > 0 {
                        Some((
                            hwpunit_to_px(ow as i32, self.dpi),
                            hwpunit_to_px(oh as i32, self.dpi),
                        ))
                    } else {
                        None
                    }
                });

                let img_id = tree.next_id();
                // [#6895] `ImageNode` 는 화면 순서를, `ImageFill` 은 이진 순서를 담는다.
                // HWPX 파서가 `hc:img` 를 정규화하게 되었으므로(그 전에는 이 축만 안 했다)
                // 여기서 되돌린다. HWP5·HWP3 도형 채움은 종전부터 이진 순서였고 이 자리가
                // 맞바꾸지 않아 색조가 반대로 그려지고 있었다.
                let (img_bright, img_contrast) = img_fill.display_brightness_contrast();
                let img_node = RenderNode::new(
                    img_id,
                    RenderNodeType::Image(ImageNode {
                        fill_mode: Some(img_fill.fill_mode),
                        original_size,
                        brightness: img_bright,
                        contrast: img_contrast,
                        effect: match img_fill.effect {
                            1 => crate::model::image::ImageEffect::GrayScale,
                            2 => crate::model::image::ImageEffect::BlackWhite,
                            3 => crate::model::image::ImageEffect::Pattern8x8,
                            _ => crate::model::image::ImageEffect::RealPic,
                        },
                        ..ImageNode::new(bin_data_id, image_data)
                    }),
                    BoundingBox::new(base_x, base_y, w, h),
                );
                parent.children.push(img_node);
            }
        }
    }

    fn max_descendant_bottom(node: &RenderNode) -> Option<f64> {
        node.children.iter().fold(None, |acc, child| {
            let child_bottom = child.bbox.y + child.bbox.height;
            let descendant_bottom = Self::max_descendant_bottom(child).unwrap_or(child_bottom);
            Some(acc.map_or(descendant_bottom, |current: f64| {
                current.max(descendant_bottom)
            }))
        })
    }

    fn min_descendant_top(node: &RenderNode) -> Option<f64> {
        node.children.iter().fold(None, |acc, child| {
            let descendant_top = Self::min_descendant_top(child).unwrap_or(child.bbox.y);
            Some(acc.map_or(descendant_top, |current: f64| current.min(descendant_top)))
        })
    }

    /// [#6174·#8153] 편집용 내용 영역과 실제 Print clip을 구분한다.
    ///
    /// 편집용 bbox는 원래 표시 영역과 겹치는 줄의 잉크만 포함한다.
    /// 영역 밖 후속 줄은 새로 수용하지 않는다. Print는 독립 도형 경계를
    /// 별도 소비하며 명시적인 원본 paint clip을 덮어쓰지 않는다.
    fn settle_textbox_clip(textbox_node: &mut RenderNode, shape_bounds: BoundingBox) {
        if textbox_node.paint_clip.is_none() {
            textbox_node.print_clip_bbox = Some(shape_bounds);
        }
        let clip_top = textbox_node.bbox.y;
        let clip_bottom = clip_top + textbox_node.bbox.height;
        let mut new_top = clip_top;
        let mut new_bottom = clip_bottom;
        for child in &textbox_node.children {
            // 원래 표시 영역과 겹치는 줄의 잉크만 확장에 참여한다.
            // 확장된 아래끝으로 다음 줄을 연쇄 수용하지 않는다.
            if matches!(child.node_type, RenderNodeType::TextLine(_))
                && (child.bbox.y >= clip_bottom || child.bbox.y + child.bbox.height <= clip_top)
            {
                continue;
            }
            new_top = new_top.min(Self::min_descendant_top(child).unwrap_or(child.bbox.y));
            new_bottom = new_bottom.max(
                Self::max_descendant_bottom(child).unwrap_or(child.bbox.y + child.bbox.height),
            );
        }
        textbox_node.bbox.y = new_top;
        textbox_node.bbox.height = new_bottom - new_top;
    }

    /// 글이 있는 문단에 저장 줄이 하나도 없어 줄을 모두 새로 나눈 글상자인가.
    fn textbox_lines_are_rebuilt(paragraphs: &[Paragraph]) -> bool {
        let mut texts = paragraphs
            .iter()
            .filter(|paragraph| !paragraph.text.trim().is_empty())
            .peekable();
        texts.peek().is_some() && texts.all(|paragraph| paragraph.line_segs.is_empty())
    }

    /// 저장 줄이 없는 글상자의 선언 높이는 새로 나눈 줄 수를 담지 못할 수 있다. 한글 2020 인쇄본은
    /// 선언 높이를 넘은 줄도 그대로 그리므로 화면과 인쇄의 표시 영역을 마지막 줄까지 넓힌다.
    fn show_rebuilt_textbox_lines(textbox_node: &mut RenderNode) {
        let Some(bottom) = Self::max_descendant_bottom(textbox_node) else {
            return;
        };
        let reach = |area: &mut BoundingBox| area.height = area.height.max(bottom - area.y);
        reach(&mut textbox_node.bbox);
        if let Some(clip) = textbox_node.print_clip_bbox.as_mut() {
            reach(clip);
        }
    }

    /// 비인라인 글상자: 절대배치 자식 도형(하단 장식 등)이 박스 세로를 넘으면
    /// 한글은 박스를 내용 높이에 맞춰 늘린다(재현 문서 B 글상자 실측 —
    /// 원본 박스가 선언보다 34px 큼). 텍스트 줄 초과는 대상이 아니다(연결
    /// 글상자 오버플로 관행 보존).
    fn expand_textbox_to_object_children(
        shape_node: &mut RenderNode,
        textbox_node: &mut RenderNode,
        bottom_padding: f64,
    ) {
        let object_bottom = textbox_node
            .children
            .iter()
            .filter(|c| !matches!(c.node_type, RenderNodeType::TextLine(_)))
            .map(|c| {
                let own = c.bbox.y + c.bbox.height;
                Self::max_descendant_bottom(c).map_or(own, |d| d.max(own))
            })
            .fold(f64::NEG_INFINITY, f64::max);
        if !object_bottom.is_finite() {
            return;
        }
        let textbox_bottom = textbox_node.bbox.y + textbox_node.bbox.height;
        if object_bottom > textbox_bottom {
            textbox_node.bbox.height = object_bottom - textbox_node.bbox.y;
        }
        let shape_bottom = shape_node.bbox.y + shape_node.bbox.height;
        let required_shape_bottom = object_bottom + bottom_padding;
        if required_shape_bottom > shape_bottom {
            shape_node.bbox.height = required_shape_bottom - shape_node.bbox.y;
        }
    }

    fn expand_inline_textbox_to_content(
        shape_node: &mut RenderNode,
        textbox_node: &mut RenderNode,
        bottom_padding: f64,
    ) {
        let Some(content_bottom) = Self::max_descendant_bottom(textbox_node) else {
            return;
        };

        let textbox_bottom = textbox_node.bbox.y + textbox_node.bbox.height;
        if content_bottom > textbox_bottom {
            textbox_node.bbox.height = content_bottom - textbox_node.bbox.y;
        }

        let shape_bottom = shape_node.bbox.y + shape_node.bbox.height;
        let required_shape_bottom = content_bottom + bottom_padding;
        if required_shape_bottom > shape_bottom {
            shape_node.bbox.height = required_shape_bottom - shape_node.bbox.y;
        }
    }

    /// 도형 내 TextBox 콘텐츠를 레이아웃한다.
    /// parent_cell_path: 상위 글상자/표의 경로 (최상위이면 빈 슬라이스)
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn layout_textbox_content(
        &self,
        tree: &mut PageLayoutContext,
        shape_node: &mut RenderNode,
        drawing: &crate::model::shape::DrawingObjAttr,
        base_x: f64,
        base_y: f64,
        w: f64,
        h: f64,
        section_index: usize,
        para_index: usize,
        control_index: usize,
        styles: &ResolvedStyleSet,
        bin_data_content: &[BinDataContent],
        overflow_map: &std::collections::HashMap<(usize, usize), Vec<Paragraph>>,
        parent_cell_path: &[CellPathEntry],
        parent_treat_as_char: bool,
        matrix_positioned: bool,
        textbox_vpos_origin_hu: Option<i32>,
        edit_source: Option<(usize, usize, &CellContext)>,
    ) {
        let text_box = match &drawing.text_box {
            Some(tb) => tb,
            None => return,
        };

        let mut textbox_path = parent_cell_path.to_vec();
        textbox_path.push(CellPathEntry {
            control_index,
            cell_index: 0,
            cell_para_index: 0,
            text_direction: 0,
        });
        shape_node.textbox_source = Some((
            section_index,
            CellContext {
                parent_para_index: para_index,
                path: textbox_path,
                in_textbox: true,
            },
        ));

        let margin_left = hwpunit_to_px(text_box.margin_left as i32, self.dpi);
        let margin_right = hwpunit_to_px(text_box.margin_right as i32, self.dpi);
        let margin_top = hwpunit_to_px(text_box.margin_top as i32, self.dpi);
        let margin_bottom = hwpunit_to_px(text_box.margin_bottom as i32, self.dpi);

        let physical_text_width = (w - margin_left - margin_right).max(0.0);
        // #10678: 한/글은 저장 줄이 없는 좁은 인라인 글상자도 셀과 같은
        // 최소 1440HU의 글줄 폭으로 나눈다. 묶음 내부 글상자도 같은 규칙이다.
        // 실제 도형 폭과 안 여백은
        // 그대로 두고, 순수 가로 본문을 새로 조판할 때만 하한을 적용한다.
        let layout_text_width = if (parent_treat_as_char || drawing.shape_attr.group_level > 0)
            && self.profile.get().hwpx_stored_layout()
            && text_box.list_attr & 0x07 == 0
            && text_box
                .paragraphs
                .iter()
                .all(|para| para.line_segs.is_empty() && para.controls.is_empty())
        {
            crate::renderer::composer::cell_inner_text_width(w, margin_left, margin_right, self.dpi)
        } else {
            physical_text_width
        };
        let inner_area = LayoutRect {
            x: base_x + margin_left,
            y: base_y + margin_top,
            width: layout_text_width,
            height: (h - margin_top - margin_bottom).max(0.0),
        };
        let mut textbox_node = RenderNode::new(
            tree.next_id(),
            RenderNodeType::TextBox,
            BoundingBox::new(
                inner_area.x,
                inner_area.y,
                inner_area.width,
                inner_area.height,
            ),
        );
        // 글상자 안 종이 기준 개체는 글상자 밖 종이 좌표에 놓인다. 글상자 clip·내용 높이에
        // 들지 않도록 따로 모아 글상자 노드 뒤에 싣는다.
        let mut paper_children: Vec<RenderNode> = Vec::new();

        if let Some(paths) = &text_box.paint_clip {
            let scale = self.dpi / 7200.0;
            textbox_node.paint_clip = Some(
                paths
                    .iter()
                    .map(|p| p.map(|x, y| (base_x + x * scale, base_y + y * scale)))
                    .collect(),
            );
        }

        // [Task #874 #3 / #930] shortcut.hwp 1 페이지 우측하단 자동번호 "1" 시각 정합:
        // 도형이 원본 (sa.original_*) 대비 확대된 마스터 페이지 글상자는 한컴이 내부
        // 글꼴을 축소 렌더링한다. base_size 가 25400 (254 pt) 인 자동번호 글상자가 현재
        // 좌표계에서 그대로 339 px 로 그려지면 본문 우측 단축키 행과 겹친다.
        //
        // [#930] 발동 조건을 두 축 모두 1.5× 초과 (= min_ratio > 1.5, 등방 확대) 로
        // 좁힌다. table-in-tbox.hwp 2 페이지처럼 한 축만 강하게 늘어난 이방 확��
        // 글상자 (sx≈1.07, sy≈8.2) 는 내부 문단이 이미 current 박스 기준으로 조판된
        // 일반 본문이므로 축소하면 안 된다 (글꼴이 1/8 로 깨짐).
        //
        // [#930] 축소 계수는 2.0 / max_ratio. #874 의 1.0 / max_ratio 는 한컴 2022
        // PDF 측정 대비 자동번호를 약 2× 과축소했다 (글리프 93 px vs PDF 187 px).
        // 단일 샘플 (shortcut.hwp 자동번호) 기반 경험적 보정이므로, 다른 등방 확대
        // 글상자 샘플이 확보되면 재검증한다.
        let sa = &drawing.shape_attr;
        let local_styles_scaled: Option<ResolvedStyleSet> = {
            let positive_current_ratio = |current: u32, original: u32| -> f64 {
                let signed_current = current as i32;
                if original > 0 && signed_current > 0 {
                    signed_current as f64 / original as f64
                } else {
                    1.0
                }
            };
            let sw_ratio = positive_current_ratio(sa.current_width, sa.original_width);
            let sh_ratio = positive_current_ratio(sa.current_height, sa.original_height);
            let max_ratio = sw_ratio.max(sh_ratio);
            let min_ratio = sw_ratio.min(sh_ratio);
            // [Task #928] 인라인 도형 (treat_as_char=true) 은 폰트 자동 축소 적용 안 함.
            // exam_kor 5p 다이어그램의 사각형 [A 단계] 가 original=(2925, 975) HU →
            // current=(6518, 1983) HU 로 2.2배 확대된 채 IR 인코딩되어 있으나 한컴은
            // 폰트를 11.5pt 그대로 유지한다. 본 ratio 축소 (#874 #3) 가 잘못 발동하여
            // 폰트가 6.88px 로 축소되던 회귀를 차단. shortcut.hwp 마스터 페이지
            // 글상자는 tac=false 라 ratio 적용 유지.
            //
            // [PR #1276] HWPX 바탕쪽 하단 글상자처럼 current size 가 음수 HWPUNIT 을
            // u32 로 보존한 값이면(예: curSz height 4294965455 = -1841) 확대율로
            // 사용하지 않는다. 이를 양수로 해석하면 sh_ratio 가 수백만 배가 되어
            // 내부 글꼴이 0px 에 가깝게 붕괴한다.
            if min_ratio > 1.5 && !parent_treat_as_char {
                let inv = (2.0 / max_ratio).min(1.0);
                let mut local = styles.clone();
                for cs in local.char_styles.iter_mut() {
                    cs.font_size *= inv;
                    cs.letter_spacing *= inv;
                    for ls in cs.letter_spacings.iter_mut() {
                        *ls *= inv;
                    }
                }
                Some(local)
            } else {
                None
            }
        };
        let styles: &ResolvedStyleSet = local_styles_scaled.as_ref().unwrap_or(styles);

        // 세로쓰기 판정: 글상자 list_attr bit 0~2 = text_direction
        // (0=가로, 1=영문 눕힘, 2=영문 세움)
        // 주의: 테이블 셀은 bit 16~18이지만 글상자 LIST_HEADER는 bit 0~2
        let text_direction = (text_box.list_attr & 0x07) as u8;
        let matrix_scope = matrix_textbox_reflow(
            matrix_positioned,
            drawing,
            text_box,
            text_direction,
            inner_area.width,
            inner_area.height,
            self.dpi,
        );
        // 쪽에 놓인 독립 가로 글상자의 저장 줄이 지금 글자 폭으로 넘치면 다시 나눈다.
        let overflowing_rows = |para: &Paragraph| {
            text_direction == 0
                && !matrix_positioned
                && !parent_treat_as_char
                && sa.group_level == 0
                && self.profile.get().hwp5_stored_pagination_layout()
                && !self.profile.get().session_edited()
                && text_box.paint_clip.is_none()
                && textbox_reflow::stored_rows_overflow(para, inner_area.width, styles, self.dpi)
        };
        let reflow_matrix_paragraph = |para: &Paragraph| {
            if !matrix_textbox_lines_need_reflow(para) {
                return false;
            }
            if overflowing_rows(para) {
                return true;
            }
            match matrix_scope {
                MatrixTextboxReflow::None => false,
                MatrixTextboxReflow::All => true,
                MatrixTextboxReflow::ExpandedGroup => {
                    // #10858 확대만으로 목록의 저장 원점을 0으로 바꾸면 한 줄짜리
                    // 항목과 이어지는 줄의 내어쓰기가 달라진다(#848).
                    let style = styles.para_styles.get(para.para_shape_id as usize);
                    let frame = ParagraphBox::content_for_style(inner_area.width, style, self.dpi);
                    // 묶음을 늘인 뒤 저장한 줄은 이미 지금 문단 폭에서 나뉘어 있다.
                    // 한/글도 그 경계를 그대로 쓰므로 옛 폭에서 나뉜 줄만 다시 나눈다.
                    // 배율을 곱한 틀은 1 HU쯤 어긋날 수 있어 폭 격자 한 칸까지 같은 폭으로 본다.
                    let already_in_frame = para.line_segs.iter().all(|row| {
                        row.segment_width.abs_diff(frame.width_hwp())
                            <= crate::renderer::layout_frame::COLUMN_WIDTH_QUANTUM_HWP as u32
                    });
                    // 폭이 같아도 다음 어절이 넉넉히 들어가는 줄은 다른 글꼴로 나눈 것이다. 한/글은
                    // 이런 줄을 다시 나눈다(문서 #851 표지 제목).
                    (!already_in_frame
                        || textbox_reflow::stored_rows_leave_room(
                            para,
                            inner_area.width,
                            styles,
                            self.dpi,
                            textbox_reflow::MinimumRoom::AverageCharacter,
                        ))
                        && (para.line_segs.iter().all(|row| row.column_start == 0)
                            || frame.origin_is_derivable())
                }
                MatrixTextboxReflow::ForeignRows => {
                    para.line_segs.iter().all(|row| row.column_start == 0)
                        && textbox_reflow::stored_rows_leave_room(
                            para,
                            inner_area.width,
                            styles,
                            self.dpi,
                            textbox_reflow::MinimumRoom::Any,
                        )
                }
                MatrixTextboxReflow::WiderParagraphs => {
                    // #10858 실제 재조판과 같은 4 HU 격자와 문단 여백을 적용한다.
                    let style = styles.para_styles.get(para.para_shape_id as usize);
                    let width = ParagraphBox::content_for_style(inner_area.width, style, self.dpi)
                        .width_hwp();
                    para.line_segs.iter().all(|row| {
                        row.column_start == 0 && row.segment_width > 0 && row.segment_width < width
                    })
                }
            }
        };
        // [#9076] 안내문을 넣고 나눈 개체 줄도 같은 사전 단계에서 이 글상자 폭으로 다시 나눈다.
        let reflows_hidden_guide_rows = text_direction == 0
            && inner_area.width > 0.0
            && text_box
                .paragraphs
                .iter()
                .any(hidden_guide_object_rows_need_reflow);
        // 폭을 줄이고 높이를 늘린 독립 인라인 글상자는 이미 현재 크기의
        // 세로 행을 저장한다. 실제 폭으로 줄 경계만 다시 나눈다.
        let refolds_resized_inline = text_direction == 0
            && parent_treat_as_char
            && self.profile.get().hwp5_stored_pagination_layout()
            && !self.profile.get().session_edited()
            && matches!(shape_node.node_type, RenderNodeType::Rectangle(_))
            && sa.group_level == 0
            && sa.render_sx > 0.0
            && sa.render_sx < 1.0
            && sa.render_sy > 1.0
            && sa.render_b == 0.0
            && sa.render_c == 0.0
            && !sa.horz_flip
            && !sa.vert_flip
            && sa.rotation_angle.rem_euclid(360) == 0
            && text_box.vertical_align == crate::model::table::VerticalAlign::Center
            && text_box.paint_clip.is_none()
            && matches!(text_box.paragraphs.as_slice(), [para]
                if matrix_textbox_lines_need_reflow(para) && !para.stored_text_partition_is_dirty()
                    && !para.cell_format_vpos_dirty);
        // 오래된 묶음 제목의 두 저장 줄은 한컴 2020이 공백 최소값으로
        // 다시 나눈다. 원본 줄 수와 세로 기준선은 유지한다.
        let refolds_legacy_centered_title = text_direction == 0
            && matrix_positioned
            && !self.profile.get().session_edited()
            && self.profile.get().hwp5_stored_pagination_layout()
            && self
                .profile
                .get()
                .stored_geometry_policy()
                .stored_rows_before_hancom_2020
            && text_box.paint_clip.is_none()
            && matches!(text_box.paragraphs.as_slice(), [para]
            if para.line_segs.len() == 2
                && matrix_textbox_lines_need_reflow(para)
                && !para.text.contains(['\r', '\t'])
                && !para.stored_text_partition_is_dirty()
                && !para.cell_format_vpos_dirty
                && styles.para_styles.get(para.para_shape_id as usize).is_some_and(|style| {
                    style.alignment == crate::model::style::Alignment::Center
                        && style.condense_min_space > 0
                }));
        let refolded_legacy_title = refolds_legacy_centered_title
            .then(|| {
                super::paragraph_layout::refold_legacy_centered_textbox_title(
                    &text_box.paragraphs[0],
                    inner_area.width,
                    styles,
                    self.dpi,
                )
            })
            .flatten();
        // 줄 자리를 종이 좌표로 저장한 글상자는 세로처럼 가로도 상자 기준으로 되돌린다. 그대로
        // 두면 상자의 종이 가로 자리가 글에 한 번 더 더해져 글이 상자 밖으로 밀린다.
        let paper_line_origin_x = textbox_paper_line_origin_x(
            &text_box.paragraphs,
            textbox_vpos_origin_hu,
            crate::renderer::px_to_hwpunit(base_x, self.dpi),
        );
        let compose_in_textbox = |para: &Paragraph| {
            let mut composed =
                crate::renderer::composer::compose_paragraph_in_context(para, styles);
            if !para.line_segs.is_empty() {
                if let Some(origin) = paper_line_origin_x {
                    for line in &mut composed.lines {
                        line.column_start = (line.column_start - origin).max(0);
                    }
                }
                return composed;
            }
            // 빈 개요 머리의 본문 거리는 줄 채움과 paint가 함께 점유한다.
            // 문서 순서로 미리 확정한 머리를 소비한다.
            if let crate::model::paragraph::NumberingMarker::Text(text, head) =
                &para.numbering_marker
            {
                if text.is_empty() {
                    composed.numbering_text = Some((text.clone(), *head));
                }
            }

            // [#4968 R4C-4] 저장 LINE_SEG가 없는 가로 글상자는 본문·표 셀과
            // 같은 fresh paragraph measurement를 사용한다. 종전에는 여기서
            // compose_paragraph의 45자 fallback을 그대로 렌더해 exact kerning
            // registry가 있어도 K0/K1 줄 경계가 항상 같았다. 저장 조판은 위에서
            // 그대로 반환해 기존 feature-detection 계약을 건드리지 않는다.
            let para_style = styles.para_styles.get(composed.para_style_id as usize);
            let margin_left = para_style.map(|style| style.margin_left).unwrap_or(0.0);
            let margin_right = para_style.map(|style| style.margin_right).unwrap_or(0.0);
            let inner_width = (inner_area.width - margin_left - margin_right).max(0.0);
            if inner_width <= 0.0 {
                return composed;
            }
            let paragraph_box = crate::renderer::composer::ParagraphBox::body_for_style(
                inner_area.width,
                para_style,
                self.dpi,
            );
            crate::renderer::composer::recompose_stored_lines_in_frame(
                &composed,
                para,
                paragraph_box,
                inner_width,
                styles,
                self.dpi,
                self.profile.get().stored_geometry_policy(),
                crate::renderer::composer::StoredRowMissPolicy::Reflow,
                &[],
            )
            .unwrap_or(composed)
        };

        // 가로로 확대된 묶음에 저장된 여러 문단이 옛 폭에서 나뉜 경우가 있다.
        // 실제 글꼴과 현재 프레임에서 한 줄 이상 합쳐지는 경우에만 새 배치를 사용한다.
        let remeasure_expanded_group = text_direction == 0
            && self.profile.get().hwpx_stored_layout()
            && !self.profile.get().session_edited()
            && matrix_positioned
            && sa.group_level > 0
            && sa.render_sx > 1.0
            && !sa.horz_flip
            && !sa.vert_flip
            && sa.rotation_angle.rem_euclid(360) == 0
            && sa.render_b == 0.0
            && sa.render_c == 0.0
            && text_box.paint_clip.is_none()
            && text_box.vertical_align == crate::model::table::VerticalAlign::Center
            && text_box.paragraphs.len() > 1
            && text_box.paragraphs.iter().all(|para| {
                para.line_segs.len() > 1
                    && !para.stored_text_partition_is_dirty()
                    && !para.cell_format_vpos_dirty
                    && !para.text.contains(['\n', '\r', '\t'])
                    && para
                        .controls
                        .iter()
                        .all(|ctrl| matches!(ctrl, Control::PageHide(_)))
            })
            && text_box
                .paragraphs
                .iter()
                .flat_map(|p| &p.line_segs)
                .try_fold(None, |previous, row| {
                    if previous.is_some_and(|(width, y)| {
                        width != row.segment_width || y > row.vertical_pos
                    }) {
                        return None;
                    }
                    Some(Some((row.segment_width, row.vertical_pos)))
                })
                .is_some();
        // #10858 확대 시 HWPX의 여러 문단을 함께 실측하는 경로가 우선이다.
        // 일부만 다시 나누면 감추기 제어가 있는 문단만 옛 폭의 저장 줄로 남는다.
        // 축소·높이 초과는 이 전용 경로보다 먼저 처리하던 순서를 유지한다.
        let reflows_matrix_lines = match matrix_scope {
            MatrixTextboxReflow::None => text_box.paragraphs.iter().any(overflowing_rows),
            MatrixTextboxReflow::All => text_box.paragraphs.iter().any(reflow_matrix_paragraph),
            MatrixTextboxReflow::ExpandedGroup
            | MatrixTextboxReflow::WiderParagraphs
            | MatrixTextboxReflow::ForeignRows => {
                !remeasure_expanded_group && text_box.paragraphs.iter().any(reflow_matrix_paragraph)
            }
        };
        let refolded_leaders = (text_direction == 0
            && self.profile.get().hwp5_stored_pagination_layout()
            && !self.profile.get().session_edited()
            && !styles.hangul2024_layout
            && text_box.paint_clip.is_none()
            && text_box.vertical_align == crate::model::table::VerticalAlign::Center)
            .then(|| {
                textbox_reflow::refold_print_leaders(
                    &text_box.paragraphs,
                    inner_area.width,
                    styles,
                    self.dpi,
                )
            })
            .flatten();
        let reflowed_textbox_paragraphs = if let Some(paragraphs) = refolded_leaders {
            Some(paragraphs)
        } else if let Some(title) = refolded_legacy_title {
            Some(vec![title])
        } else if reflows_matrix_lines || reflows_hidden_guide_rows {
            let mut paragraphs = text_box.paragraphs.clone();
            for index in 0..paragraphs.len() {
                let matrix_lines = reflow_matrix_paragraph(&text_box.paragraphs[index]);
                let hidden_guide_rows = reflows_hidden_guide_rows
                    && hidden_guide_object_rows_need_reflow(&paragraphs[index]);
                if !matrix_lines && !hidden_guide_rows {
                    continue;
                }
                let previous_end =
                    crate::renderer::composer::paragraph_flow_end(&paragraphs[index]);
                if matrix_lines {
                    reflow_matrix_textbox_para(
                        &mut paragraphs[index],
                        inner_area.width,
                        styles,
                        self.dpi,
                    );
                } else {
                    textbox_reflow::in_frame(
                        &mut paragraphs[index],
                        inner_area.width,
                        styles,
                        self.dpi,
                    );
                }
                // 줄 수가 바뀌면 뒤 문단도 새 흐름 끝에서 이어진다. 저장 쪽/글상자
                // 리셋은 공통 vpos 재계산기가 보존하며 이전 줄의 끝과 구분한다.
                if crate::renderer::composer::paragraph_flow_end(&paragraphs[index]) != previous_end
                {
                    crate::renderer::composer::recalculate_section_vpos(
                        &mut paragraphs,
                        index,
                        None,
                        previous_end,
                        styles,
                        self.dpi,
                        false,
                    );
                }
            }
            Some(paragraphs)
        } else if refolds_resized_inline {
            let mut paragraphs = text_box.paragraphs.clone();
            textbox_reflow::refold_preserving_row_geometry(
                &mut paragraphs[0],
                inner_area.width,
                styles,
                self.dpi,
            );
            Some(paragraphs)
        } else if remeasure_expanded_group {
            let mut fresh = text_box.paragraphs.clone();
            let mut shrank = false;
            let fits = fresh.iter_mut().all(|para| {
                let previous = para.line_segs.len();
                para.line_segs.clear();
                let rows = compose_in_textbox(para).lines.len();
                shrank |= rows < previous;
                rows <= previous
            });
            (fits && shrank).then_some(fresh)
        } else {
            None
        };
        let textbox_paragraphs = reflowed_textbox_paragraphs
            .as_deref()
            .unwrap_or(&text_box.paragraphs);

        // [#5721] page-기준 vpos 재기저화(origin 빼기)는 저장 vpos 스트림 **전체**가
        // page 좌표일 때만 유효하다. box 좌표 스트림(첫 문단 vpos 가 origin 미만)
        // 에서 줄 단위로 발동하면, origin 을 우연히 넘는 뒤쪽 문단만 재기저화되어
        // 순서가 꺾인다 — 2568129 글상자 실측: 제목 표 문단 vpos 228.6px(17145HU) 가
        // origin(~199px) 을 넘어 29.4px 로 내려앉아 앞의 발신처 표(110.3px) **위**에
        // 그려졌다. 첫 유효 vpos 가 origin 이상인 스트림에만 origin 을 유지한다.
        let textbox_vpos_origin_hu = textbox_vpos_origin_hu.filter(|origin| {
            textbox_paragraphs
                .iter()
                .find_map(|p| p.line_segs.first())
                .map(|seg| seg.vertical_pos >= *origin)
                .unwrap_or(false)
        });

        // 빈 텍스트박스에 오버플로우 문단이 매핑되어 있는지 확인 (가로/세로 공통)
        let key = (para_index, control_index);
        if let Some(overflow_paras) = overflow_map.get(&key) {
            if text_direction != 0 {
                // 세로쓰기 오버플로우 수신: 오버플로우 문단을 세로 레이아웃으로 렌더링
                self.layout_vertical_textbox_text_with_paras(
                    tree,
                    &mut textbox_node,
                    overflow_paras,
                    text_box,
                    styles,
                    &inner_area,
                    text_direction,
                    section_index,
                    para_index,
                    control_index,
                    parent_cell_path,
                );
            } else {
                // 이 텍스트박스는 연결된 텍스트박스의 타겟: 오버플로우 문단 렌더링
                let composed_paras: Vec<_> = overflow_paras
                    .iter()
                    .map(|p| crate::renderer::composer::compose_paragraph_in_context(p, styles))
                    .collect();
                let mut para_y = inner_area.y;
                for (tb_para_idx, composed) in composed_paras.iter().enumerate() {
                    let para = &overflow_paras[tb_para_idx];
                    if let Some(first_ls) = para.line_segs.first() {
                        let vpos_y = inner_area.y
                            + textbox_vpos_px(
                                first_ls.vertical_pos,
                                textbox_vpos_origin_hu,
                                self.dpi,
                            );
                        para_y = vpos_y.max(para_y);
                    }
                    let para_col_area = LayoutRect {
                        y: para_y,
                        ..inner_area
                    };
                    let cell_ctx = CellContext {
                        in_textbox: true,
                        parent_para_index: para_index,
                        path: {
                            let mut p = parent_cell_path.to_vec();
                            p.push(CellPathEntry {
                                control_index,
                                cell_index: 0,
                                cell_para_index: tb_para_idx,
                                text_direction: 0,
                            });
                            p
                        },
                    };
                    let is_last_para = tb_para_idx + 1 == composed_paras.len();
                    let headed = self.resolved_paragraph_head(composed, para, styles);
                    para_y = self.layout_composed_paragraph(
                        tree,
                        &mut textbox_node,
                        headed.as_ref().unwrap_or(composed),
                        styles,
                        &para_col_area,
                        para_y,
                        0,
                        composed.lines.len(),
                        section_index,
                        tb_para_idx,
                        Some(cell_ctx),
                        true,
                        is_last_para,
                        0.0,
                        Some(para),
                        None,
                        None, // 도형 컨텍스트 — wrap zone 무관
                    );
                }
            }
            if !textbox_node.children.is_empty() {
                if parent_treat_as_char {
                    Self::expand_inline_textbox_to_content(
                        shape_node,
                        &mut textbox_node,
                        margin_bottom,
                    );
                } else {
                    Self::expand_textbox_to_object_children(
                        shape_node,
                        &mut textbox_node,
                        margin_bottom,
                    );
                    Self::settle_textbox_clip(&mut textbox_node, shape_node.bbox);
                }
                shape_node.children.push(textbox_node);
            }
            return;
        }

        // 연결된 글상자로 넘어간 문단은 이 상자에서 그리지 않는다(가로/세로 공통).
        let para_count =
            textbox_linked_overflow_start(&textbox_paragraphs).unwrap_or(textbox_paragraphs.len());

        // 세로쓰기: 오버플로우 감지 후 세로 레이아웃으로 분기
        if text_direction != 0 {
            self.layout_vertical_textbox_text_with_paras(
                tree,
                &mut textbox_node,
                &textbox_paragraphs[..para_count],
                text_box,
                styles,
                &inner_area,
                text_direction,
                section_index,
                para_index,
                control_index,
                parent_cell_path,
            );
            if !textbox_node.children.is_empty() {
                if parent_treat_as_char {
                    Self::expand_inline_textbox_to_content(
                        shape_node,
                        &mut textbox_node,
                        margin_bottom,
                    );
                } else {
                    Self::expand_textbox_to_object_children(
                        shape_node,
                        &mut textbox_node,
                        margin_bottom,
                    );
                    Self::settle_textbox_clip(&mut textbox_node, shape_node.bbox);
                }
                shape_node.children.push(textbox_node);
            }
            return;
        }

        let mut composed_paras: Vec<_> = textbox_paragraphs[..para_count]
            .iter()
            .map(compose_in_textbox)
            .collect();

        // 글머리표는 글상자 안에서도 본문·표 칸과 같은 자리에 그린다.
        for (para, comp) in textbox_paragraphs.iter().zip(composed_paras.iter_mut()) {
            let bullet = styles
                .para_styles
                .get(para.para_shape_id as usize)
                .is_some_and(|style| style.head_type == crate::model::style::HeadType::Bullet);
            if bullet {
                if let Some(marked) = self.apply_paragraph_numbering(Some(comp), para, styles, 0) {
                    *comp = marked;
                }
            }
        }

        // AutoNumber(Page) 치환: 글상자 안의 쪽번호 필드를 현재 페이지 번호로 변환
        let current_pn = self.current_page_number.get();
        if current_pn > 0 {
            for (pi, para) in textbox_paragraphs[..para_count].iter().enumerate() {
                if para.controls.iter().any(|c| {
                    matches!(c, crate::model::control::Control::AutoNumber(an)
                        if an.number_type == crate::model::control::AutoNumberType::Page)
                }) {
                    if let Some(comp) = composed_paras.get_mut(pi) {
                        self.substitute_page_auto_numbers_in_composed(para, comp, current_pn);
                    }
                }
            }
        }

        // AutoNumber(TotalPage) 치환: 글상자 안의 총쪽수 필드를 문서 전체 쪽수로 변환
        let total_pages = self.total_pages.get();
        if total_pages != Some(0) {
            for (pi, para) in textbox_paragraphs[..para_count].iter().enumerate() {
                if para.controls.iter().any(|c| {
                    matches!(c, crate::model::control::Control::AutoNumber(an)
                        if an.number_type == crate::model::control::AutoNumberType::TotalPage)
                }) {
                    if let Some(comp) = composed_paras.get_mut(pi) {
                        self.substitute_total_page_auto_numbers_in_composed(
                            para,
                            comp,
                            total_pages,
                        );
                    }
                }
            }
        }

        // 저장 줄이 없는 글상자는 세로 정렬에 쓸 줄 끝을 저장 좌표로 알 수 없다. 이때는
        // 문단을 위쪽 정렬로 실제 배치한 결과의 끝으로 정렬량을 정하고, 배치한 노드를
        // 그만큼 옮긴다. 측정이 앞 간격·줄 간격 규칙을 따로 흉내 내지 않는다.
        let align_by_laid_out_flow = matches!(
            text_box.vertical_align,
            crate::model::table::VerticalAlign::Center | crate::model::table::VerticalAlign::Bottom
        ) && textbox_paragraphs[..para_count]
            .iter()
            .all(|p| p.line_segs.is_empty());

        // 넘친 줄을 다시 나눈 아래 정렬 글상자는 줄이 늘어도 마지막 줄을 상자 아래에 맞춘다.
        // 한/글 인쇄는 늘어난 첫 줄을 상자 위로 올려 찍고 상자에서 자르지 않는다
        // (문서 #744 102쪽 장 제목).
        let refolded_rows_rise = text_box.vertical_align
            == crate::model::table::VerticalAlign::Bottom
            && reflowed_textbox_paragraphs.is_some()
            && text_box.paragraphs.iter().any(overflowing_rows);

        // 세로 정렬: 전체 콘텐츠 높이를 계산하여 center/bottom 오프셋 적용
        let mut content_height_for_align = 0.0f64;
        let mut vert_offset = {
            use crate::model::table::VerticalAlign;
            match text_box.vertical_align {
                VerticalAlign::Center | VerticalAlign::Bottom => {
                    // 전체 콘텐츠 높이 = line_seg 끝 위치와 글상자 내부 non-TAC 개체 높이의 최대값.
                    //
                    // HWPX hy-002처럼 글상자 문단이 빈 line_seg + non-TAC 그림 하나로 구성되면
                    // line_seg 높이만으로 CENTER 오프셋을 계산할 수 없다. 그렇게 하면 그림이 실제
                    // 콘텐츠 높이에서 빠지고, 아래 picture container가 오프셋 이후 남은 높이로
                    // 줄어들어 한컴보다 과도하게 축소된다.
                    let mut total_content_height = textbox_paragraphs[..para_count]
                        .iter()
                        .flat_map(|p| p.line_segs.last())
                        .map(|ls| {
                            textbox_vpos_px(ls.vertical_pos, textbox_vpos_origin_hu, self.dpi)
                                + hwpunit_to_px(ls.line_height, self.dpi)
                        })
                        .last()
                        .unwrap_or(0.0);

                    for (para_idx, para) in textbox_paragraphs[..para_count].iter().enumerate() {
                        let para_vpos = para
                            .line_segs
                            .first()
                            .map(|ls| {
                                normalize_textbox_vpos_hu(ls.vertical_pos, textbox_vpos_origin_hu)
                            })
                            .unwrap_or(0);
                        let picture_lift = textbox_picture_band_lift_hu(
                            &textbox_paragraphs[..para_count],
                            para_idx,
                        );
                        for ctrl in &para.controls {
                            let child_frame = match ctrl {
                                Control::Picture(pic) if !pic.common.treat_as_char => Some((
                                    textbox_floating_picture_offset_hu(&pic.common, picture_lift),
                                    pic.common.height,
                                )),
                                Control::Shape(shape)
                                    if !shape.common().treat_as_char
                                        && !textbox_child_uses_paper_origin(shape.common()) =>
                                {
                                    Some((
                                        textbox_child_shape_vertical_offset_hu(shape, para),
                                        shape.common().height,
                                    ))
                                }
                                _ => None,
                            };

                            if let Some((offset, height)) = child_frame {
                                let top = para_vpos.saturating_add(offset);
                                let bottom = top.saturating_add(height as i32);
                                total_content_height =
                                    total_content_height.max(hwpunit_to_px(bottom, self.dpi));
                            }
                            // 저장 줄 경로는 저장 표 프레임을 쓴다. 저장 줄 없는 제한 표는
                            // 실제 행 하한과 두 바깥 여백을 포함하며 프레임 확장과 같은 값을 쓴다.
                            if let Control::Table(table) = ctrl {
                                let bottom = if align_by_laid_out_flow {
                                    ShapeObject::restricted_textbox_table_bottom_hu(table)
                                } else {
                                    textbox_stored_table_bottom_hu(table)
                                };
                                if let Some(bottom) = bottom {
                                    // 띠가 앵커 줄을 민 자리차지 표는 앞 문단 끝이 문단 위끝이다.
                                    let lift = if table.common.text_wrap == TextWrap::TopAndBottom {
                                        textbox_stored_table_anchor_lift_hu(
                                            &textbox_paragraphs[..para_count],
                                            para_idx,
                                            styles,
                                            self.dpi,
                                        )
                                    } else {
                                        0
                                    };
                                    total_content_height = total_content_height.max(hwpunit_to_px(
                                        para_vpos.saturating_sub(lift).saturating_add(bottom),
                                        self.dpi,
                                    ));
                                }
                            }
                        }
                        // [#5820 축2] 저장 lineseg 가 없는 문단(기계생성 로고 줄)은
                        // TAC 인라인 개체 높이가 곧 그 줄의 콘텐츠 높이다 — 제외하면
                        // 콘텐츠 높이 0 으로 계산돼 CENTER 오프셋이 반칸(+21.2px)
                        // 과대해지고 로고가 글상자 아래로 흘러넘친다(156560092:
                        // 한글 로고 B 상자-상대 top +2.4 vs rhwp +21.2). lineseg 가
                        // 있으면 그 lh 가 이미 줄을 계상하므로 이중 가산하지 않는다.
                        if para.line_segs.is_empty() {
                            let tac_max: i32 = para
                                .controls
                                .iter()
                                .filter_map(|ctrl| match ctrl {
                                    Control::Picture(pic) if pic.common.treat_as_char => {
                                        Some(pic.common.height as i32)
                                    }
                                    Control::Shape(shape)
                                        if shape.as_ref().common().treat_as_char =>
                                    {
                                        Some(shape.as_ref().common().height as i32)
                                    }
                                    Control::Equation(eq) if eq.common.treat_as_char => {
                                        Some(crate::renderer::equation::flow_height_hwp(eq) as i32)
                                    }
                                    _ => None,
                                })
                                .max()
                                .unwrap_or(0);
                            if tac_max > 0 {
                                let bottom = para_vpos.saturating_add(tac_max);
                                total_content_height =
                                    total_content_height.max(hwpunit_to_px(bottom, self.dpi));
                            }
                        }
                    }

                    content_height_for_align = total_content_height;
                    if align_by_laid_out_flow {
                        0.0
                    } else {
                        let free_space = inner_area.height - total_content_height;
                        let free_space = if refolded_rows_rise {
                            free_space
                        } else {
                            free_space.max(0.0)
                        };
                        match text_box.vertical_align {
                            VerticalAlign::Center => free_space / 2.0,
                            VerticalAlign::Bottom => free_space,
                            _ => 0.0,
                        }
                    }
                }
                _ => 0.0,
            }
        };

        let flow_first_child = textbox_node.children.len();
        // 문단 테두리·배경은 표 칸처럼 이 글상자 안에서만 모아 그린다. 글상자를 품은
        // 칸이나 본문의 묶음에 섞이지 않도록 따로 모으고 되돌린다.
        let parent_border_ranges = std::mem::take(&mut *self.para_border_ranges.borrow_mut());
        let parent_border_scope = self.collect_cell_para_borders.replace(true);
        let parent_border_override = self.border_box_override.replace(None);
        let mut paragraph_origins = Vec::with_capacity(composed_paras.len());
        let mut para_y = inner_area.y + vert_offset;
        // [PK-40987] 빈 앵커 문단의 자리차지 표 띠가 차지한 흐름의 가장 아래끝(글상자 글 영역 기준).
        let mut topbottom_band_bottom = 0.0f64;
        for (tb_para_idx, composed) in composed_paras.iter().enumerate() {
            // vpos 기반 수직 위치: 원본 HWP 파일에서는 vertical_pos가 누적 절대값,
            // 편집 후 reflow된 문단은 vertical_pos=0이므로 incremental para_y와 비교하여
            // 더 큰 값 사용 (원본 호환 + 편집 후 정상 배치 모두 지원)
            let para = &textbox_paragraphs[tb_para_idx];
            if let Some(first_ls) = para.line_segs.first() {
                let vpos_y = inner_area.y
                    + vert_offset
                    + textbox_vpos_px(first_ls.vertical_pos, textbox_vpos_origin_hu, self.dpi);
                para_y = vpos_y.max(para_y);
            }
            paragraph_origins.push(para_y);
            // [#6651] 글자처럼 개체 폭 합을 첫 줄 글자 오프셋(`first_line_x_offset`)으로
            // 넘기지 않는다. 그 오프셋은 "개체를 문단 시작에 놓고 글자를 뒤에" 두던 옛
            // 모델의 것이고, 지금은 `layout_composed_paragraph` 의 `run_tacs` 분기가 개체의
            // 글자 위치에서 `tac_w` 를 전진시키며 아래 인라인 개체 렌더러가 개체를 그 자리에
            // 놓는다. 오프셋을 겹쳐 주면 글자만 개체 폭만큼 두 번 밀린다 — table-in-tbox
            // 2쪽 "␣[그림]␣서비스 기간" 의 '서' 가 134.3 (한/글 116.8, 그림 17.5).
            let para_col_area = LayoutRect {
                y: para_y,
                ..inner_area
            };
            let cell_ctx = CellContext {
                in_textbox: true,
                parent_para_index: para_index,
                path: {
                    let mut p = parent_cell_path.to_vec();
                    p.push(CellPathEntry {
                        control_index,
                        cell_index: 0,
                        cell_para_index: tb_para_idx,
                        text_direction: 0,
                    });
                    p
                },
            };
            let is_last_para = tb_para_idx + 1 == composed_paras.len();
            let para_first_child = textbox_node.children.len();
            let headed = self.resolved_paragraph_head(composed, para, styles);
            para_y = self.layout_composed_paragraph(
                tree,
                &mut textbox_node,
                headed.as_ref().unwrap_or(composed),
                styles,
                &para_col_area,
                para_y,
                0,
                composed.lines.len(),
                section_index,
                tb_para_idx,
                Some(cell_ctx),
                true,
                is_last_para,
                0.0,
                Some(para),
                None,
                None, // 도형 컨텍스트 — wrap zone 무관
            );
            // [PK-40987] 빈 앵커 문단의 자리차지 표는 흐름을 차지한다. 다음 문단은 표 띠 아래에서
            // 시작하고 앵커 문단의 빈 줄은 띠에 흡수된다(띠가 줄보다 짧으면 줄을 지킨다).
            if let Some((band_top, band)) = textbox_topbottom_table_band_extent_px(para, self.dpi) {
                let para_start = paragraph_origins[tb_para_idx];
                let anchor_has_text = !para
                    .text
                    .chars()
                    .all(|c| c.is_whitespace() || c == '\u{FFFC}');
                if anchor_has_text {
                    // 글 있는 앵커: 띠에 걸리는 첫 줄부터 이 문단의 뒤 줄을 띠 아래로 민다.
                    let (top, bottom) = (para_start + band_top, para_start + band);
                    let mut shift = 0.0f64;
                    for node in &mut textbox_node.children[para_first_child..] {
                        if shift == 0.0
                            && matches!(node.node_type, RenderNodeType::TextLine(_))
                            && node.bbox.y < bottom
                            && node.bbox.y + node.bbox.height > top
                        {
                            shift = bottom - node.bbox.y;
                        }
                        if shift > 0.0 {
                            Self::translate_subtree_y(node, shift);
                        }
                    }
                    para_y += shift;
                }
                para_y = para_y.max(para_start + band);
                topbottom_band_bottom = topbottom_band_bottom.max(para_start + band - inner_area.y);
            }
        }

        if align_by_laid_out_flow {
            let flow_bottom = textbox_node.children[flow_first_child..]
                .iter()
                .map(|node| node.bbox.y + node.bbox.height - inner_area.y)
                .fold(topbottom_band_bottom, f64::max);
            let free_space =
                (inner_area.height - content_height_for_align.max(flow_bottom)).max(0.0);
            vert_offset = match text_box.vertical_align {
                crate::model::table::VerticalAlign::Center => free_space / 2.0,
                _ => free_space,
            };
            if vert_offset > 0.0 {
                for origin in &mut paragraph_origins {
                    *origin += vert_offset;
                }
                for node in &mut textbox_node.children[flow_first_child..] {
                    Self::translate_subtree_y(node, vert_offset);
                }
                for range in &mut self.para_border_ranges.borrow_mut().iter_mut() {
                    range.2 += vert_offset;
                    range.4 += vert_offset;
                    for band in &mut range.10 {
                        band.top += vert_offset;
                        band.bottom += vert_offset;
                        if let Some((_, origin_y)) = band.anchor.as_mut() {
                            *origin_y += vert_offset;
                        }
                    }
                }
                let parent_path: Vec<(usize, usize, usize)> = parent_cell_path
                    .iter()
                    .map(|e| (e.control_index, e.cell_index, e.cell_para_index))
                    .collect();
                tree.translate_inline_shape_positions_y(
                    |(sec, para, _, path)| {
                        *sec == section_index
                            && *para == para_index
                            && path.len() == parent_path.len() + 1
                            && path.starts_with(&parent_path)
                            && path
                                .last()
                                .is_some_and(|&(ci, cell, _)| ci == control_index && cell == 0)
                    },
                    vert_offset,
                );
            }
        }
        self.render_para_border_groups(
            tree,
            &composed_paras,
            &mut textbox_node,
            styles,
            &inner_area,
            bin_data_content,
            flow_first_child,
        );
        *self.para_border_ranges.borrow_mut() = parent_border_ranges;
        self.collect_cell_para_borders.set(parent_border_scope);
        self.border_box_override.set(parent_border_override);

        // 텍스트 박스 내 인라인 도형 컨트롤 렌더링
        // treat_as_char 도형은 텍스트 흐름 내 문단 시작 위치에 배치
        // 오버플로우된 문단은 제외 (다른 텍스트박스에서 처리)

        let mut inline_y = inner_area.y + vert_offset; // 텍스트 영역 시작 위치
        for (pi, para) in textbox_paragraphs[..para_count].iter().enumerate() {
            // 중첩 도형·표의 선택 주소는 글상자를 소유한 실제 셀 경로에서 이어 간다.
            // 기존 그리기용 경로와 좌표는 그대로 보존한다.
            let edit_context = edit_source
                .filter(|_| {
                    para.controls
                        .iter()
                        .any(|control| matches!(control, Control::Shape(_) | Control::Table(_)))
                })
                .map(|(section, control, ctx)| {
                    let mut ctx = ctx.clone();
                    ctx.in_textbox = true;
                    ctx.path.push(CellPathEntry {
                        control_index: control,
                        cell_index: 0,
                        cell_para_index: pi,
                        text_direction: 0,
                    });
                    (section, ctx)
                });
            // 글과 개체가 같은 실제 문단 배치 결과를 소비한다. 떠 있는 개체의
            // paint 끝을 다음 문단 원점으로 사용하면 글 흐름과 소유가 갈라진다.
            let para_start_y = paragraph_origins[pi];

            // 문단 정렬 조회
            let para_alignment = if pi < composed_paras.len() {
                let para_style_id = composed_paras[pi].para_style_id as usize;
                styles
                    .para_styles
                    .get(para_style_id)
                    .map(|s| s.alignment)
                    .unwrap_or(Alignment::Left)
            } else {
                Alignment::Left
            };

            // [#6465] 인라인 개체가 놓인 **그 줄**을 쓴다 — 첫 줄이 아니다.
            //
            // 저장 사다리가 문단을 두 줄로 적고 개체를 둘째 줄에 배정한 형상
            // (156677575 13쪽: `tp=0`/`tp=9`, 개체 둘 다 text pos 9 = 둘째 줄 시작)
            // 에서 첫 줄로 재면 ① 정렬 기준 폭이 첫 줄 공백 9자만큼 부풀고
            // ② 개체 앞 전진이 그 9자를 또 더하고 ③ y 가 첫 줄 것이 된다.
            // 방출 경로(`emit_line_runs`)는 이미 둘째 줄에 싣고 있었다.
            let inline_line_idx: usize = composed_paras
                .get(pi)
                .and_then(|comp| {
                    let first_tac = comp.tac_controls.iter().map(|(pos, _, _)| *pos).min()?;
                    comp.lines
                        .iter()
                        .enumerate()
                        .rev()
                        .find(|(_, line)| line.char_start <= first_tac)
                        .map(|(idx, _)| idx)
                })
                .unwrap_or(0);
            // 개체가 놓인 줄의 y — 저장 사다리의 그 줄 `vertical_pos` 를 따른다.
            let mut inline_obj_y = if inline_line_idx > 0 {
                para.line_segs
                    .get(inline_line_idx)
                    .map(|seg| {
                        inner_area.y
                            + vert_offset
                            + textbox_vpos_px(seg.vertical_pos, textbox_vpos_origin_hu, self.dpi)
                    })
                    .unwrap_or(para_start_y)
            } else {
                para_start_y
            };

            // 문단 시작 위치로 inline_y 갱신 (이전 문단보다 앞으로 가지 않도록)
            inline_y = inline_y.max(para_start_y);

            // 인라인 개체도 글자처럼 문단 여백·첫 줄 들여쓰기 안에서 정렬한다.
            let line_frame = |line: usize| -> (f64, f64) {
                let (left, right) = styles
                    .para_styles
                    .get(para.para_shape_id as usize)
                    .map(|style| {
                        (
                            crate::renderer::layout::table_layout::effective_margin_left_line(
                                style.margin_left,
                                style.indent,
                                line,
                            ),
                            style.margin_right,
                        )
                    })
                    .unwrap_or_default();
                (
                    inner_area.x + left,
                    (inner_area.width - left - right).max(0.0),
                )
            };
            let (first_x, first_width) = line_frame(inline_line_idx);

            // 인라인(treat_as_char) 컨트롤의 총 너비를 먼저 계산하여 정렬에 사용
            let mut total_inline_width = 0.0f64;
            let mut max_inline_height = 0.0f64;
            let mut floating_picture_height = 0.0f64;
            for ctrl in &para.controls {
                match ctrl {
                    Control::Shape(shape) => {
                        let child_common = shape.as_ref().common();
                        if child_common.treat_as_char {
                            let (width, height) = inline_object_slot_px(child_common, self.dpi);
                            total_inline_width += width;
                            max_inline_height = max_inline_height.max(height);
                        }
                    }
                    Control::Picture(pic) => {
                        if pic.common.treat_as_char {
                            let (width, height) = inline_object_slot_px(&pic.common, self.dpi);
                            total_inline_width += width;
                            max_inline_height = max_inline_height.max(height);
                        }
                    }
                    Control::Equation(eq) => {
                        total_inline_width += hwpunit_to_px(
                            crate::renderer::equation::inline_box::horizontal_metrics(eq)
                                .occupied_width_hwp(),
                            self.dpi,
                        );
                        max_inline_height = max_inline_height.max(hwpunit_to_px(
                            crate::renderer::equation::flow_height_hwp(eq) as i32,
                            self.dpi,
                        ));
                    }
                    Control::Table(table) if table.common.treat_as_char => {
                        total_inline_width += hwpunit_to_px(table.flow_width_hu() as i32, self.dpi)
                            + hwpunit_to_px(table.outer_margin_left as i32, self.dpi)
                            + hwpunit_to_px(table.outer_margin_right as i32, self.dpi);
                    }
                    _ => {}
                }
            }

            // 인라인 컨트롤의 시작 x 위치 (정렬 기반)
            // 이미지+텍스트 전체 폭을 기준으로 정렬 (함께 센터링)
            let first_line_text_width: f64 =
                if total_inline_width > 0.0 && pi < composed_paras.len() {
                    if let Some(first_line) = composed_paras[pi].lines.get(inline_line_idx) {
                        let tab_width = styles
                            .para_styles
                            .get(composed_paras[pi].para_style_id as usize)
                            .map(|s| styles.default_tab_width(s.default_tab_width))
                            .unwrap_or(0.0);
                        first_line
                            .runs
                            .iter()
                            .map(|run| {
                                let mut ts = run.text_style(styles);
                                ts.default_tab_width = tab_width;
                                estimate_text_width(&run.text, &ts)
                            })
                            .sum()
                    } else {
                        0.0
                    }
                } else {
                    0.0
                };
            // [#5820 축3] 한글은 오른쪽 정렬 폭에서 말미 공백을 제외한다 — 글상자
            // [로고A][로고B][공백5] RIGHT 문단에서 포함하면 로고가 말미 공백 폭
            // (32.7px)만큼 좌측 이탈한다(156560092 실측: 한글 로고 B 우변 여백
            // 4.1px vs rhwp 36.8). paragraph_layout 의 셀-밖 Right 제외 규칙과
            // 같은 계약이다.
            //
            // [Issue #6173] 말미 판정은 **마지막 인라인 개체 뒤**부터다 —
            // `[로고A][공백4][로고B][공백2]` 는 공백 6칸 run 하나로 합성되므로
            // run 만 보고 뒤에서 세면 로고 사이 4칸(26.7px)까지 걷어내 로고가
            // 그만큼 우측으로 밀리고 마지막 로고가 글상자 밖으로 잘린다.
            // paragraph_layout 의 셀-밖 Right 경로와 **같은 헬퍼**를 쓴다.
            let trailing_ws_width: f64 =
                if para_alignment == Alignment::Right && pi < composed_paras.len() {
                    let comp = &composed_paras[pi];
                    comp.lines
                        .get(inline_line_idx)
                        .map(|line| {
                            let line_end = line.char_start
                                + line
                                    .runs
                                    .iter()
                                    .map(|r| r.text.chars().count())
                                    .sum::<usize>();
                            let last_obj = comp
                                .tac_controls
                                .iter()
                                .map(|(pos, _, _)| *pos)
                                .filter(|pos| *pos >= line.char_start && *pos <= line_end)
                                .max();
                            trailing_space_width_after_last_inline_object(
                                line,
                                last_obj,
                                styles,
                                false,
                                estimate_text_width,
                            )
                        })
                        .unwrap_or(0.0)
                } else {
                    0.0
                };
            let total_line_width = total_inline_width + first_line_text_width - trailing_ws_width;
            let mut inline_x = match para_alignment {
                Alignment::Center | Alignment::Distribute => {
                    first_x + (first_width - total_line_width).max(0.0) / 2.0
                }
                Alignment::Right => first_x + (first_width - total_line_width).max(0.0),
                _ => first_x,
            };

            let control_text_positions = para.control_text_positions();
            // [#6465] 개체 앞 전진은 **그 개체가 놓인 줄의 시작**부터 잰다. 0 부터 재면
            // 앞 줄의 글자 폭까지 더해 개체가 그만큼 우측으로 밀린다.
            let mut text_cursor = composed_paras
                .get(pi)
                .and_then(|comp| comp.lines.get(inline_line_idx))
                .map(|line| line.char_start)
                .unwrap_or(0);

            // 개체가 여러 줄에 나뉘면 개체마다 **자기 줄**의 정렬 시작·글자 전진 원점·y 를 쓴다.
            // 위 기준 줄 하나(#6465)로 모두 재면 줄바꿈된 개체가 첫 줄 오른쪽으로 이어 붙어
            // 글상자 밖으로 나간다. 줄 y 는 저장 사다리가 있으면 그 줄의 vpos, 없으면 조판한
            // 줄 높이·줄 간격의 누적이다(본문 글줄이 쓰는 것과 같은 값).
            let tac_line_plan = composed_paras.get(pi).and_then(|comp| {
                let tac_width = |ctrl: &Control| -> Option<(f64, f64)> {
                    match ctrl {
                        Control::Shape(shape) if shape.as_ref().common().treat_as_char => {
                            Some(inline_object_slot_px(shape.as_ref().common(), self.dpi))
                        }
                        Control::Picture(pic) if pic.common.treat_as_char => {
                            Some(inline_object_slot_px(&pic.common, self.dpi))
                        }
                        Control::Equation(eq) => Some((
                            hwpunit_to_px(
                                crate::renderer::equation::flow_width_hwp(eq) as i32,
                                self.dpi,
                            ),
                            hwpunit_to_px(
                                crate::renderer::equation::flow_height_hwp(eq) as i32,
                                self.dpi,
                            ),
                        )),
                        Control::Table(table) if table.common.treat_as_char => Some((
                            hwpunit_to_px(table.flow_width_hu() as i32, self.dpi)
                                + hwpunit_to_px(table.outer_margin_left as i32, self.dpi)
                                + hwpunit_to_px(table.outer_margin_right as i32, self.dpi),
                            0.0,
                        )),
                        _ => None,
                    }
                };
                // 개체의 줄은 표 셀 배치와 같은 공통 결과로 정한다. 저장 줄과 현재 프레임의 줄은
                // 원시 제어 슬롯(PARA_TEXT) 경계로 소속을 정한다. 글자 번호로 투영하면 글자 없는
                // 문단의 줄 시작이 모두 0 으로 겹쳐, 뒤 줄 개체가 첫 줄 끝에 이어 붙는다(#9021).
                // 공통 결과가 없는 문단(인라인이 아닌 컨트롤이 섞인 합성 줄)은 글자 번호로 판정한다.
                let owner_lines = comp
                    .control_line_indices(para)
                    .filter(|lines| lines.iter().all(|line| *line < comp.lines.len()));
                let line_of = |ci: usize| -> Option<usize> {
                    if let Some(lines) = owner_lines.as_ref() {
                        return lines.get(ci).copied();
                    }
                    let pos = control_text_positions.get(ci).copied()?;
                    Some(
                        comp.lines
                            .iter()
                            .enumerate()
                            .rev()
                            .find(|(_, line)| line.char_start <= pos)
                            .map(|(idx, _)| idx)
                            .unwrap_or(0),
                    )
                };
                let ctrl_line: Vec<Option<usize>> = para
                    .controls
                    .iter()
                    .enumerate()
                    .map(|(ci, ctrl)| {
                        tac_width(ctrl)?;
                        line_of(ci)
                    })
                    .collect();
                let lines_used: std::collections::BTreeSet<usize> =
                    ctrl_line.iter().flatten().copied().collect();
                if lines_used.len() < 2 {
                    return None;
                }
                let tab_width = styles
                    .para_styles
                    .get(comp.para_style_id as usize)
                    .map(|s| styles.default_tab_width(s.default_tab_width))
                    .unwrap_or(0.0);
                let mut start_x = Vec::with_capacity(comp.lines.len());
                let mut line_y = Vec::with_capacity(comp.lines.len());
                let mut line_h = Vec::with_capacity(comp.lines.len());
                let mut cursor_y = para_start_y;
                for (li, line) in comp.lines.iter().enumerate() {
                    let (mut w, mut h) = (0.0f64, 0.0f64);
                    for (ci, ctrl) in para.controls.iter().enumerate() {
                        if ctrl_line[ci] == Some(li) {
                            if let Some((cw, ch)) = tac_width(ctrl) {
                                w += cw;
                                h = h.max(ch);
                            }
                        }
                    }
                    let text_w: f64 = line
                        .runs
                        .iter()
                        .map(|run| {
                            let mut ts = run.text_style(styles);
                            ts.default_tab_width = tab_width;
                            estimate_text_width(&run.text, &ts)
                        })
                        .sum();
                    // 본문과 같은 소유 줄·말미 공백 계약을 쓴다. 마지막 개체 앞의
                    // 공백은 개체 사이 내용이므로 가운데·오른쪽 정렬 폭에 남긴다.
                    let last_inline_object_pos = ctrl_line
                        .iter()
                        .enumerate()
                        .filter(|(_, owner)| **owner == Some(li))
                        .filter_map(|(ci, _)| control_text_positions.get(ci).copied())
                        .max();
                    let center_excludes_trailing_ws = center_alignment_excludes_trailing_space(
                        para_alignment,
                        line,
                        last_inline_object_pos,
                        li + 1 == comp.lines.len(),
                        !crate::renderer::para_has_no_stored_line_segs(para),
                    );
                    let trailing_ws_width =
                        if para_alignment == Alignment::Right || center_excludes_trailing_ws {
                            trailing_space_width_after_last_inline_object(
                                line,
                                last_inline_object_pos,
                                styles,
                                center_excludes_trailing_ws,
                                estimate_text_width,
                            )
                        } else {
                            0.0
                        };
                    let total = w + text_w - trailing_ws_width;
                    let (line_x, line_width) = line_frame(li);
                    start_x.push(match para_alignment {
                        Alignment::Center | Alignment::Distribute => {
                            line_x + (line_width - total).max(0.0) / 2.0
                        }
                        Alignment::Right => line_x + (line_width - total).max(0.0),
                        _ => line_x,
                    });
                    let y = para
                        .line_segs
                        .get(li)
                        .map(|seg| {
                            inner_area.y
                                + vert_offset
                                + textbox_vpos_px(
                                    seg.vertical_pos,
                                    textbox_vpos_origin_hu,
                                    self.dpi,
                                )
                        })
                        .unwrap_or(cursor_y);
                    line_y.push(y);
                    line_h.push(h);
                    cursor_y = y + hwpunit_to_px(line.line_height + line.line_spacing, self.dpi);
                }
                Some((ctrl_line, start_x, line_y, line_h))
            });
            let mut plan_line: Option<usize> = None;
            let picture_lift = textbox_picture_band_lift_hu(&textbox_paragraphs[..para_count], pi);

            for (ctrl_idx_in_para, ctrl) in para.controls.iter().enumerate() {
                if let Some((ctrl_line, start_x, line_y, line_h)) = tac_line_plan.as_ref() {
                    if let Some(line) = ctrl_line.get(ctrl_idx_in_para).copied().flatten() {
                        if plan_line != Some(line) {
                            plan_line = Some(line);
                            inline_x = start_x[line];
                            text_cursor = composed_paras[pi].lines[line].char_start;
                            inline_obj_y = line_y[line];
                            max_inline_height = line_h[line];
                        }
                    }
                }
                let ctrl_text_pos = control_text_positions
                    .get(ctrl_idx_in_para)
                    .copied()
                    .unwrap_or(text_cursor);
                let mut advance_to_control = |inline_x: &mut f64| {
                    if ctrl_text_pos > text_cursor && pi < composed_paras.len() {
                        *inline_x += measure_composed_text_range_width(
                            &composed_paras[pi],
                            styles,
                            text_cursor,
                            ctrl_text_pos,
                        );
                        text_cursor = ctrl_text_pos;
                    }
                };

                match ctrl {
                    Control::Shape(shape) => {
                        let child_common = shape.as_ref().common();

                        let child_w = hwpunit_to_px(child_common.width as i32, self.dpi);
                        let child_h = hwpunit_to_px(child_common.height as i32, self.dpi);

                        // 웹한글기안기는 글상자 안 종이 기준 사각형(세로 597px)을 글상자 위끝이
                        // 아니라 종이 위끝에서 잰 자리에 그린다.
                        let paper_anchored = textbox_child_uses_paper_origin(child_common);
                        let (child_x, child_y) = if child_common.treat_as_char {
                            // 인라인 도형: 텍스트 내 삽입 위치까지의 advance를 반영하여 배치
                            advance_to_control(&mut inline_x);
                            let margin = &child_common.margin;
                            let x = inline_x + hwpunit_to_px(margin.left as i32, self.dpi);
                            inline_x += inline_object_slot_px(child_common, self.dpi).0;
                            (x, inline_obj_y + hwpunit_to_px(margin.top as i32, self.dpi))
                        } else if paper_anchored {
                            let x = if matches!(
                                child_common.horz_rel_to,
                                crate::model::shape::HorzRelTo::Paper
                            ) {
                                0.0
                            } else {
                                base_x
                            };
                            (
                                x + hwpunit_to_px(child_common.horizontal_offset as i32, self.dpi),
                                hwpunit_to_px(child_common.vertical_offset as i32, self.dpi),
                            )
                        } else {
                            // 절대 위치 도형 — 세로 기준이 Para(앵커 문단)이면 글상자
                            // 상단이 아니라 앵커 문단의 시작 y 에서 오프셋을 적용한다.
                            let anchor_y = if matches!(
                                child_common.vert_rel_to,
                                crate::model::shape::VertRelTo::Para
                            ) {
                                para_start_y
                            } else {
                                base_y
                            };
                            // 문단/단 기준은 글상자 테두리가 아니라 안 여백을
                            // 제외한 텍스트 프레임에서 시작한다. 밴드 계산과
                            // 실제 개체가 같은 가로 원점을 소비한다.
                            let anchor_x = if matches!(
                                child_common.horz_rel_to,
                                crate::model::shape::HorzRelTo::Para
                                    | crate::model::shape::HorzRelTo::Column
                            ) {
                                inner_area.x
                            } else {
                                base_x
                            };
                            (
                                anchor_x
                                    + hwpunit_to_px(
                                        child_common.horizontal_offset as i32,
                                        self.dpi,
                                    ),
                                anchor_y
                                    + hwpunit_to_px(
                                        textbox_child_shape_vertical_offset_hu(shape, para),
                                        self.dpi,
                                    ),
                            )
                        };

                        // #8323: a floating group wholly beyond a group-owned
                        // textbox's source frame is not visible in Hancom Print.
                        // Do not let its distant bounds expand the enclosing rectangle.
                        if matrix_positioned
                            && matches!(shape.as_ref(), ShapeObject::Group(_))
                            && !child_common.treat_as_char
                            && !paper_anchored
                            && child_common.vert_rel_to == VertRelTo::Para
                            && child_common.text_wrap == TextWrap::InFrontOfText
                            && child_y >= inner_area.y + inner_area.height
                        {
                            continue;
                        }

                        // 중첩 도형: 현재 글상자의 경로 엔트리를 추가하여 자식에 전달
                        let mut nested_parent_path = parent_cell_path.to_vec();
                        nested_parent_path.push(CellPathEntry {
                            control_index,
                            cell_index: 0,
                            cell_para_index: pi,
                            text_direction: 0,
                        });
                        let empty_map = std::collections::HashMap::new();
                        let first_new_child = textbox_node.children.len();
                        self.layout_shape_object(
                            tree,
                            &mut textbox_node,
                            shape.as_ref(),
                            child_x,
                            child_y,
                            child_w,
                            child_h,
                            section_index,
                            para_index,
                            ctrl_idx_in_para,
                            styles,
                            bin_data_content,
                            &empty_map,
                            &nested_parent_path,
                            None, // [Task #1138] TODO: layout_textbox_content 에 cell ctx propagate (별도 후속)
                            false,
                            edit_context
                                .as_ref()
                                .map(|(sec, ctx)| (*sec, ctrl_idx_in_para, ctx)),
                        );
                        if paper_anchored {
                            paper_children.extend(textbox_node.children.drain(first_new_child..));
                        }
                    }
                    Control::Picture(pic) => {
                        // [Task #1171] 글상자 내부 picture — cellPath sentinel(cell_index=0)을
                        // 빌드해 ImageNode.cell_context 로 전달. text-run(1963행)/표 경로와 동일 패턴.
                        // 식별자: (바깥 Shape control_index, cell_index=0, 글상자 문단 pi). innerControlIdx 는
                        // layout_picture 의 control_index 인자(= ctrl_idx_in_para)로 별도 전달된다.
                        let pic_cell_ctx = CellContext {
                            in_textbox: true,
                            parent_para_index: para_index,
                            path: {
                                let mut p = parent_cell_path.to_vec();
                                p.push(CellPathEntry {
                                    control_index,
                                    cell_index: 0,
                                    cell_para_index: pi,
                                    text_direction: 0,
                                });
                                p
                            },
                        };
                        if pic.common.treat_as_char {
                            // 인라인 이미지: 텍스트 내 삽입 위치까지의 advance를 반영하여 배치
                            advance_to_control(&mut inline_x);
                            let pic_w = hwpunit_to_px(pic.common.width as i32, self.dpi);
                            let pic_h = hwpunit_to_px(pic.common.height as i32, self.dpi);
                            // [Task #477] 도형 컨테이너 폭 초과 시 비율 유지 클램프
                            let clamped_w = pic_w.min(inner_area.width);
                            let clamped_h = if pic_w > 0.0 {
                                pic_h * (clamped_w / pic_w)
                            } else {
                                pic_h
                            };
                            // A saved object line owns its baseline, which need
                            // not be the bottom of the object box. Preserve the
                            // baseline proportion for each inline picture when
                            // the complete saved line matches this object row.
                            // Without an authoritative row, keep the existing
                            // composed bottom alignment (#5820).
                            let baseline_fraction = para
                                .line_segs
                                .get(inline_line_idx)
                                .filter(|line| {
                                    !para.stored_text_partition_is_dirty()
                                        && !para.cell_format_vpos_dirty
                                        && line.tag
                                            & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                            == 0
                                        && line.line_height > 0
                                        && line.baseline_distance >= 0
                                        && line.baseline_distance <= line.line_height
                                        && (max_inline_height
                                            - hwpunit_to_px(line.line_height, self.dpi))
                                            .abs()
                                            <= self.dpi / 7200.0
                                })
                                .map(|line| {
                                    f64::from(line.baseline_distance)
                                        / f64::from(line.line_height)
                                })
                                .unwrap_or(1.0);
                            // 바깥 여백은 개체 자리에 든다. 저장 줄 높이도 위아래 여백을 더한 값이다.
                            let margin = &pic.common.margin;
                            let margin_top = hwpunit_to_px(margin.top as i32, self.dpi);
                            let slot_h = clamped_h
                                + margin_top
                                + hwpunit_to_px(margin.bottom as i32, self.dpi);
                            let pic_container = LayoutRect {
                                x: inline_x + hwpunit_to_px(margin.left as i32, self.dpi),
                                // [#6465] 개체가 뒤 줄에 배정됐으면 그 줄의 y 를 쓴다.
                                y: inline_obj_y
                                    + margin_top
                                    + (max_inline_height - slot_h).max(0.0) * baseline_fraction,
                                width: clamped_w,
                                height: clamped_h,
                            };
                            // [Task #1151 v4] 글상자 내부 picture (inline) — section/para/control
                            // 전달하여 findPictureAtClick 의 secIdx undefined skip 차단.
                            self.layout_picture(
                                tree,
                                &mut textbox_node,
                                pic,
                                &pic_container,
                                bin_data_content,
                                Alignment::Left,
                                Some(section_index),
                                Some(para_index),
                                Some(ctrl_idx_in_para),
                                Some(&pic_cell_ctx),
                                styles,
                            );
                            inline_x += clamped_w
                                + hwpunit_to_px(margin.left as i32 + margin.right as i32, self.dpi);
                        } else {
                            // 절대 위치 이미지
                            // 그림 배치는 저장 오프셋을 더하므로 유효 자리와의 차이만 원점에 싣는다.
                            let effective_offset =
                                textbox_floating_picture_offset_hu(&pic.common, picture_lift);
                            let origin_shift = effective_offset.saturating_sub(
                                crate::renderer::float_placement::signed_hwpunit(
                                    pic.common.vertical_offset,
                                ),
                            );
                            // 줄을 민 그림은 그 줄이 아니라 문단 위끝부터 남은 높이를 쓴다.
                            // 원본 음수 오프셋이 줄 밀림보다 크면 원점 보정량이 양수여도
                            // 그림이 차지하는 영역은 여전히 저장 줄 위에서 시작한다.
                            let frame_top = if picture_lift > 0
                                && textbox_picture_pushes_first_line(&pic.common)
                            {
                                inline_y + hwpunit_to_px(effective_offset, self.dpi)
                            } else {
                                inline_y
                            };
                            // 오프셋은 바깥 여백 상자를 가리키고 그림은 그 안쪽에서 시작한다.
                            // 본문 그림(`picture_outer_box`)과 같은 규칙이다.
                            let page_number = self.current_page_number.get();
                            let margin_x = match pic.common.horz_align.on_page(page_number) {
                                HorzAlign::Left | HorzAlign::Inside => {
                                    i32::from(pic.common.margin.left)
                                }
                                _ => 0,
                            };
                            let margin_y = match pic.common.vert_align {
                                VertAlign::Top | VertAlign::Inside => {
                                    i32::from(pic.common.margin.top)
                                }
                                _ => 0,
                            };
                            let pic_container = LayoutRect {
                                x: inner_area.x + hwpunit_to_px(margin_x, self.dpi),
                                y: inline_y
                                    + hwpunit_to_px(
                                        origin_shift.saturating_add(margin_y),
                                        self.dpi,
                                    ),
                                width: inner_area.width,
                                height: (inner_area.height - (frame_top - inner_area.y)).max(0.0),
                            };
                            // [Task #1151 v4] 글상자 내부 picture (absolute) — section/para/control 전달.
                            self.layout_picture(
                                tree,
                                &mut textbox_node,
                                pic,
                                &pic_container,
                                bin_data_content,
                                para_alignment,
                                Some(section_index),
                                Some(para_index),
                                Some(ctrl_idx_in_para),
                                Some(&pic_cell_ctx),
                                styles,
                            );
                            // 떠 있는 그림은 줄 높이에 들지 않는다. 뒤 줄 안 그림의 기준선을
                            // 이 높이로 재면 그림이 아래로 밀린다. 다음 문단의 자리만 비운다.
                            floating_picture_height = floating_picture_height
                                .max(hwpunit_to_px(pic.common.height as i32, self.dpi));
                        }
                    }
                    Control::Equation(eq) => {
                        // 글상자 내 수식: 항상 글자처럼 인라인 배치
                        let eq_w = hwpunit_to_px(
                            crate::renderer::equation::inline_box::horizontal_metrics(eq)
                                .occupied_width_hwp(),
                            self.dpi,
                        );
                        let eq_h = hwpunit_to_px(
                            crate::renderer::equation::flow_height_hwp(eq) as i32,
                            self.dpi,
                        );
                        // [Task #962] 글상자 내부 paragraph 의 inline equation 은
                        // paragraph_layout 가 layout_composed_paragraph 경로에서 정확한
                        // gap 위치 (text 사이) 에 emit 한다. 본 두번째 loop 는
                        // paragraph_layout 미지원 이전의 legacy fallback. paragraph_layout
                        // 가 이미 inline_shape_position 으로 등록한 경우 중복 emit 차단.
                        // (시험지 page 2 문14 <보기> textbox 의 6개 inline 수식이
                        //  paragraph_layout + 본 분기 양쪽에서 각각 emit → 중복).
                        let equiv_cell_ctx = CellContext {
                            in_textbox: true,
                            parent_para_index: para_index,
                            path: {
                                let mut p = parent_cell_path.to_vec();
                                p.push(CellPathEntry {
                                    control_index,
                                    cell_index: 0,
                                    cell_para_index: pi,
                                    text_direction: 0,
                                });
                                p
                            },
                        };
                        if tree
                            .get_inline_shape_position(
                                section_index,
                                pi,
                                ctrl_idx_in_para,
                                Some(&equiv_cell_ctx),
                            )
                            .is_some()
                        {
                            // paragraph_layout 가 이미 emit — inline_x 만 advance
                            inline_x += eq_w;
                        } else {
                            let (eq_x, eq_y) = {
                                let x = inline_x;
                                inline_x += eq_w;
                                (x, inline_obj_y)
                            };

                            let font_size_px = hwpunit_to_px(eq.font_size as i32, self.dpi);
                            let super::super::equation::PaintParts {
                                layout_box,
                                color_str,
                                svg_content,
                            } = super::super::equation::paint_parts(eq, self.dpi);

                            let eq_node = RenderNode::new(
                                tree.next_id(),
                                RenderNodeType::Equation(EquationNode {
                                    svg_content,
                                    layout_box,
                                    color_str,
                                    color: eq.color,
                                    script: eq.script.clone(),
                                    font_size: font_size_px,
                                    section_index: Some(section_index),
                                    para_index: Some(para_index),
                                    control_index: Some(ctrl_idx_in_para),
                                    cell_index: None,
                                    cell_para_index: None,
                                    note_ref: None,
                                }),
                                BoundingBox::new(
                                    crate::renderer::equation::inline_box::horizontal_metrics(eq)
                                        .content_origin_x(eq_x, self.dpi),
                                    eq_y,
                                    hwpunit_to_px(
                                        crate::renderer::equation::inline_box::horizontal_metrics(
                                            eq,
                                        )
                                        .content_width_hwp,
                                        self.dpi,
                                    ),
                                    eq_h,
                                ),
                            );
                            textbox_node.children.push(eq_node);
                        }
                    }
                    Control::Table(table) => {
                        // TextBox 내 인라인 표 렌더링
                        // 현재 글상자의 경로 + 이 문단의 표 컨트롤 인덱스를 전달
                        let mut table_enclosing_path = parent_cell_path.to_vec();
                        table_enclosing_path.push(CellPathEntry {
                            control_index,
                            cell_index: 0,
                            cell_para_index: pi,
                            text_direction: 0,
                        });
                        // 호스트 문단의 정렬 속성
                        let host_align = styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .map(|ps| ps.alignment)
                            .unwrap_or(Alignment::Left);
                        // 글상자 안에서 글앞으로/글뒤로 떠 있는 표는 자기 가로·세로 오프셋 자리에 놓는다.
                        // 글상자 안의 단·문단 기준은 글상자 글 영역이다.
                        // [PK-40987] 빈 앵커 문단의 자리차지 표도 자기 오프셋 자리에 놓는다(흐름 전진은
                        // 문단 단계가 같은 띠로 이미 반영했다).
                        let floating_offset = textbox_floating_table_offset_px(
                            &table.common,
                            table.outer_margin_left,
                            table.outer_margin_top,
                            align_by_laid_out_flow,
                            self.dpi,
                        )
                        .or_else(|| {
                            textbox_topbottom_table_band_px(para, table, self.dpi)
                                .map(|(dx, dy, _)| (dx, dy))
                        })
                        .or_else(|| {
                            textbox_stored_topbottom_table_offset_px(
                                para,
                                table,
                                textbox_stored_table_anchor_lift_hu(
                                    &textbox_paragraphs[..para_count],
                                    pi,
                                    styles,
                                    self.dpi,
                                ),
                                self.dpi,
                            )
                        });
                        let table_ctx = CellContext {
                            in_textbox: true,
                            parent_para_index: para_index,
                            path: table_enclosing_path.clone(),
                        };
                        let inline_origin = table
                            .common
                            .treat_as_char
                            .then(|| {
                                tree.get_inline_shape_position(
                                    section_index,
                                    pi,
                                    ctrl_idx_in_para,
                                    Some(&table_ctx),
                                )
                            })
                            .flatten();
                        let table_inline_x = if table.common.treat_as_char {
                            advance_to_control(&mut inline_x);
                            let x =
                                inline_x + hwpunit_to_px(table.outer_margin_left as i32, self.dpi);
                            inline_x += hwpunit_to_px(table.flow_width_hu() as i32, self.dpi)
                                + hwpunit_to_px(table.outer_margin_left as i32, self.dpi)
                                + hwpunit_to_px(table.outer_margin_right as i32, self.dpi);
                            Some(inline_origin.map_or(x, |(x, _)| x))
                        } else {
                            floating_offset.map(|(dx, _)| inner_area.x + dx)
                        };
                        let dy = floating_offset.map_or(0.0, |(_, dy)| dy);
                        let fallback_y = if table.common.treat_as_char {
                            // 같은 저장 줄에 글자처럼 취급 표가 둘 이상이면 표 셀·글줄 경로와 같은
                            // 공유 기준선에 앉힌다. 줄 높이가 바깥 상자와 같은 표가 줄 소유자이고
                            // 나머지는 자기 높이의 85% 를 그 기준선 위에 둔다(#7049·#7150). 모두 줄
                            // 상단에 붙이면 낮은 표가 높이 차만큼 위로 뜬다(#9021).
                            let owner_line = |ci: usize| {
                                tac_line_plan
                                    .as_ref()
                                    .and_then(|(ctrl_line, ..)| {
                                        ctrl_line.get(ci).copied().flatten()
                                    })
                                    .unwrap_or(inline_line_idx)
                            };
                            let table_line = owner_line(ctrl_idx_in_para);
                            let line_tables = || {
                                para.controls
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(ci, ctrl)| match ctrl {
                                        Control::Table(other)
                                            if other.common.treat_as_char
                                                && owner_line(ci) == table_line =>
                                        {
                                            Some(other.as_ref())
                                        }
                                        _ => None,
                                    })
                            };
                            para.line_segs
                                .get(table_line)
                                .filter(|line| {
                                    !para.stored_text_partition_is_dirty()
                                        && !para.cell_format_vpos_dirty
                                        && line.tag
                                            & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                            == 0
                                        && line.line_height > 0
                                        && line_tables().count() >= 2
                                })
                                .and_then(|line| {
                                    super::stored_tac_frame::line_table_owner(
                                        line_tables(),
                                        hwpunit_to_px(line.line_height, self.dpi),
                                        styles,
                                        self.dpi,
                                    )
                                })
                                .map_or(
                                    inline_obj_y
                                        + hwpunit_to_px(table.outer_margin_top as i32, self.dpi),
                                    |(owner_h, owner_om_top)| {
                                        super::stored_tac_frame::companion_table_top(
                                            inline_obj_y,
                                            owner_h,
                                            owner_om_top,
                                            hwpunit_to_px(table.common.height as i32, self.dpi),
                                        )
                                    },
                                )
                        } else {
                            // 자유 배치 표는 글자의 가운데/아래 정렬 전 문단 원점을 유지한다.
                            let free_table = align_by_laid_out_flow
                                && !table.common.flow_with_text
                                && floating_offset.is_some()
                                && matches!(
                                    table.common.text_wrap,
                                    TextWrap::InFrontOfText | TextWrap::BehindText
                                );
                            para_start_y + dy - if free_table { vert_offset } else { 0.0 }
                        };
                        let table_y = inline_origin.map_or(fallback_y, |(_, y)| y);
                        let table_bottom = self.layout_embedded_table(
                            tree,
                            &mut textbox_node,
                            table,
                            styles,
                            &inner_area,
                            table_y,
                            Some((
                                section_index,
                                para_index,
                                &table_enclosing_path,
                                ctrl_idx_in_para,
                            )),
                            bin_data_content,
                            host_align,
                            table_inline_x,
                            edit_context.as_ref().map(|(sec, ctx)| (*sec, ctx)),
                        );
                        if table.common.treat_as_char
                            || !matches!(
                                table.common.text_wrap,
                                TextWrap::InFrontOfText | TextWrap::BehindText
                            )
                        {
                            inline_y = table_bottom;
                        }
                    }
                    _ => {}
                }
            }
            // 인라인 컨트롤의 최대 높이만큼 y 전진
            inline_y += max_inline_height.max(floating_picture_height);
        }
        if !textbox_node.children.is_empty() {
            if parent_treat_as_char {
                Self::expand_inline_textbox_to_content(
                    shape_node,
                    &mut textbox_node,
                    margin_bottom,
                );
            } else {
                Self::expand_textbox_to_object_children(
                    shape_node,
                    &mut textbox_node,
                    margin_bottom,
                );
                if let Some(height) = stored_grown_textbox_height_hu(
                    drawing,
                    text_box,
                    &textbox_paragraphs[..para_count],
                ) {
                    let height = hwpunit_to_px(height, self.dpi);
                    shape_node.bbox.height = shape_node.bbox.height.max(height);
                    textbox_node.bbox.height = textbox_node
                        .bbox
                        .height
                        .max(height - margin_top - margin_bottom);
                }
                let mut print_bounds = shape_node.bbox;
                if refolded_rows_rise && vert_offset < 0.0 {
                    print_bounds.y += vert_offset;
                    print_bounds.height -= vert_offset;
                }
                Self::settle_textbox_clip(&mut textbox_node, print_bounds);
            }
            // 연결된 글상자로 넘기는 내용이 없을 때만 자기 줄을 모두 보인다.
            if para_count == text_box.paragraphs.len()
                && Self::textbox_lines_are_rebuilt(&text_box.paragraphs)
            {
                Self::show_rebuilt_textbox_lines(&mut textbox_node);
            }
            shape_node.children.push(textbox_node);
        }
        shape_node.children.extend(paper_children);
    }

    /// 글상자 세로쓰기 레이아웃
    ///
    /// 텍스트 방향: 위→아래, 열(column)은 오른쪽→왼쪽
    /// text_direction: 1=영문 눕힘(회전), 2=영문 세움(직립)
    /// 정렬 매핑: Top→오른쪽(첫 열), Center→중앙, Bottom→왼쪽
    #[allow(clippy::too_many_arguments)]
    fn layout_vertical_textbox_text_with_paras(
        &self,
        tree: &mut PageLayoutContext,
        shape_node: &mut RenderNode,
        paragraphs: &[Paragraph],
        text_box: &crate::model::shape::TextBox,
        styles: &ResolvedStyleSet,
        inner_area: &LayoutRect,
        text_direction: u8,
        section_index: usize,
        para_index: usize,
        control_index: usize,
        parent_cell_path: &[CellPathEntry],
    ) {
        use super::super::composer::compose_paragraph;

        // 1. line_seg 기반으로 composed lines를 열(column)로 변환
        struct CharInfo {
            ch: char,
            style: TextStyle,
            char_style_id: u32,
            para_style_id: u16,
            cell_para_index: usize,
            char_offset: usize,
            is_para_end: bool,
        }

        struct ColumnInfo {
            start_idx: usize,
            end_idx: usize,
            col_width: f64, // line_height + line_spacing (px), 마지막 칼럼은 line_height만
            col_spacing: f64, // 항상 0 (line_spacing이 col_width에 흡수됨)
            total_height: f64,
            alignment: Alignment,
            absorbed_spacing: f64, // 흡수된 line_spacing (px) — 마지막 칼럼 후처리용
        }

        let composed_paras: Vec<_> = paragraphs
            .iter()
            .map(|p| crate::renderer::composer::compose_paragraph_in_context(p, styles))
            .collect();

        let get_alignment = |para_style_id: u16| -> Alignment {
            styles
                .para_styles
                .get(para_style_id as usize)
                .map(|s| s.alignment)
                .unwrap_or(Alignment::Left)
        };

        let mut chars: Vec<CharInfo> = Vec::new();
        let mut columns: Vec<ColumnInfo> = Vec::new();

        for (cp_idx, composed) in composed_paras.iter().enumerate() {
            let para = &paragraphs[cp_idx];
            let alignment = get_alignment(composed.para_style_id);

            if composed.lines.is_empty() {
                // 빈 문단: 빈 열 추가
                // 칼럼 너비 = line_height + line_spacing (전체 피치를 칼럼에 흡수)
                let ls = para.line_segs.first();
                let spacing = ls
                    .map(|l| hwpunit_to_px(l.line_spacing, self.dpi))
                    .unwrap_or(0.0);
                columns.push(ColumnInfo {
                    start_idx: chars.len(),
                    end_idx: chars.len(),
                    col_width: ls
                        .map(|l| {
                            hwpunit_to_px(l.line_height.saturating_add(l.line_spacing), self.dpi)
                        })
                        .unwrap_or(13.0),
                    col_spacing: 0.0,
                    total_height: 0.0,
                    alignment,
                    absorbed_spacing: spacing,
                });
                continue;
            }

            let mut char_offset = 0usize;
            for (line_idx, line) in composed.lines.iter().enumerate() {
                let ls = para.line_segs.get(line_idx);
                // 칼럼 너비 = line_height + line_spacing (전체 피치 흡수)
                let col_width = ls
                    .map(|l| hwpunit_to_px(l.line_height.saturating_add(l.line_spacing), self.dpi))
                    .unwrap_or(13.0);
                let col_spacing = 0.0;
                let absorbed_spacing = ls
                    .map(|l| hwpunit_to_px(l.line_spacing, self.dpi))
                    .unwrap_or(0.0);

                let col_start = chars.len();
                let mut col_height = 0.0;

                for run in &line.runs {
                    let text_style = run.text_style(styles);
                    for ch in run.text.chars() {
                        if ch == '\n' || ch == '\r' {
                            char_offset += 1;
                            continue;
                        }
                        let is_rotate = is_vertical_rotate_char(ch);
                        let needs_rotation = is_rotate || (text_direction == 1 && !is_cjk_char(ch));
                        // 세로쓰기에서 구두점/기호만 반칸 advance (영문/숫자는 캐릭터 높이)
                        let half_advance =
                            needs_rotation || (!is_cjk_char(ch) && !ch.is_ascii_alphanumeric());
                        let advance = if half_advance {
                            text_style.font_size * 0.5
                        } else {
                            text_style.font_size
                        };
                        chars.push(CharInfo {
                            ch,
                            style: text_style.clone(),
                            char_style_id: run.char_style_id,
                            para_style_id: composed.para_style_id,
                            cell_para_index: cp_idx,
                            char_offset,
                            is_para_end: false,
                        });
                        col_height += advance;
                        char_offset += 1;
                    }
                }

                if line_idx == composed.lines.len() - 1 {
                    if let Some(last) = chars.last_mut() {
                        if last.cell_para_index == cp_idx {
                            last.is_para_end = true;
                        }
                    }
                }

                columns.push(ColumnInfo {
                    start_idx: col_start,
                    end_idx: chars.len(),
                    col_width,
                    col_spacing,
                    total_height: col_height,
                    alignment,
                    absorbed_spacing,
                });
            }
        }

        if chars.is_empty() && columns.iter().all(|c| c.start_idx == c.end_idx) {
            return;
        }

        // 마지막 칼럼은 뒤에 간격이 불필요하므로 흡수된 line_spacing분 제거
        if let Some(last_col) = columns.last_mut() {
            last_col.col_width -= last_col.absorbed_spacing;
        }

        // 2. 열 배치 x좌표 계산 (오른쪽→왼쪽)
        let total_cols_width: f64 = if columns.is_empty() {
            0.0
        } else {
            columns.iter().map(|c| c.col_width).sum::<f64>()
                + columns[..columns.len() - 1]
                    .iter()
                    .map(|c| c.col_spacing)
                    .sum::<f64>()
        };

        use crate::model::table::VerticalAlign;
        // 열이 셀보다 넓으면 첫 열이 오른쪽 가장자리에서 시작하도록 클램핑
        let right_aligned = inner_area.x + inner_area.width - total_cols_width;
        let cols_x_start = match text_box.vertical_align {
            VerticalAlign::Top => right_aligned,
            VerticalAlign::Center => {
                let centered = inner_area.x + (inner_area.width - total_cols_width) / 2.0;
                centered.min(right_aligned)
            }
            VerticalAlign::Bottom => inner_area.x.min(right_aligned),
        };

        // 3. 각 글자를 TextLine + TextRun 노드로 생성
        let mut col_x = cols_x_start + total_cols_width;

        for col in &columns {
            col_x -= col.col_width;

            let free_space = (inner_area.height - col.total_height).max(0.0);
            let y_start = inner_area.y
                + match col.alignment {
                    Alignment::Center | Alignment::Distribute => free_space / 2.0,
                    Alignment::Right => free_space,
                    _ => 0.0,
                };
            let mut char_y = y_start;
            let col_bottom = inner_area.y + inner_area.height;

            for i in col.start_idx..col.end_idx {
                let ci = &chars[i];
                let is_rotate = is_vertical_rotate_char(ci.ch);
                let needs_rotation = is_rotate || (text_direction == 1 && !is_cjk_char(ci.ch));
                // 세로쓰기에서 구두점/기호만 반칸 advance (영문/숫자는 캐릭터 높이)
                let half_advance =
                    needs_rotation || (!is_cjk_char(ci.ch) && !ci.ch.is_ascii_alphanumeric());
                let advance = if half_advance {
                    ci.style.font_size * 0.5
                } else {
                    ci.style.font_size
                };

                // 열 높이 초과 시 렌더링 중단
                if char_y + advance > col_bottom + 0.5 {
                    break;
                }

                let char_width = if is_cjk_char(ci.ch) || is_rotate {
                    ci.style.font_size
                } else if needs_rotation {
                    ci.style.font_size
                } else {
                    ci.style.font_size * 0.5
                };

                let char_x = col_x + (col.col_width - char_width) / 2.0;
                // 기호 대체: 세로 형태 Unicode가 있으면 대체 문자를 사용 (회전 불필요)
                let (render_ch, rotation) = if needs_rotation {
                    if let Some(sub) = vertical_substitute_char(ci.ch) {
                        (sub, 0.0)
                    } else {
                        (ci.ch, 90.0)
                    }
                } else {
                    (ci.ch, 0.0)
                };

                let cell_ctx = CellContext {
                    in_textbox: true,
                    parent_para_index: para_index,
                    path: {
                        let mut p = parent_cell_path.to_vec();
                        p.push(CellPathEntry {
                            control_index,
                            cell_index: 0,
                            cell_para_index: ci.cell_para_index,
                            text_direction,
                        });
                        p
                    },
                };

                let line_id = tree.next_id();
                let mut line_node = RenderNode::new(
                    line_id,
                    RenderNodeType::TextLine(TextLineNode::new(advance, advance * 0.85)),
                    BoundingBox::new(char_x, char_y, char_width, advance),
                );

                let run_id = tree.next_id();
                let run_node = RenderNode::new(
                    run_id,
                    RenderNodeType::TextRun(TextRunNode {
                        text: render_ch.to_string(),
                        style: ci.style.clone(),
                        char_shape_id: Some(ci.char_style_id),
                        para_shape_id: Some(ci.para_style_id),
                        section_index: Some(section_index),
                        para_index: Some(ci.cell_para_index),
                        char_start: Some(ci.char_offset),
                        cell_context: Some(cell_ctx),
                        is_para_end: ci.is_para_end,
                        is_line_break_end: false,
                        rotation,
                        is_vertical: true,
                        char_overlap: None,
                        border_fill_id: styles
                            .char_styles
                            .get(ci.char_style_id as usize)
                            .map(|cs| cs.border_fill_id)
                            .unwrap_or(0),
                        baseline: advance * 0.85,
                        field_marker: FieldMarkerType::None,
                        layout_positions: None,
                        display_text: None,
                    }),
                    BoundingBox::new(char_x, char_y, char_width, advance),
                );

                line_node.children.push(run_node);
                shape_node.children.push(line_node);

                char_y += advance;
            }

            col_x -= col.col_spacing;
        }
    }

    pub(crate) fn curve_to_path_commands_scaled(
        &self,
        curve: &crate::model::shape::CurveShape,
        base_x: f64,
        base_y: f64,
        sx: f64,
        sy: f64,
    ) -> Vec<PathCommand> {
        curve_geometry::commands(curve, |x, y| {
            (
                base_x + x * self.dpi / 7200.0 * sx,
                base_y + y * self.dpi / 7200.0 * sy,
            )
        })
    }

    /// TopAndBottom 모드 글상자들의 앵커 문단별 예약 높이 계산
    /// 각 (앵커 문단 인덱스, 글상자 하단 y) 쌍을 반환
    /// 앵커 문단 이전 문단은 글상자 위에, 앵커 문단부터는 글상자 아래에 배치됨
    pub(crate) fn calculate_shape_reserved_heights(
        &self,
        paragraphs: &[Paragraph],
        items: &[PageItem],
        col_area: &LayoutRect,
        body_area: &LayoutRect,
    ) -> Vec<(usize, f64)> {
        use crate::model::shape::TextWrap;

        let mut result: Vec<(usize, f64)> = Vec::new();

        for item in items {
            let (para_index, control_index) = match item {
                PageItem::Shape {
                    para_index,
                    control_index,
                } => (para_index, control_index),
                PageItem::Table {
                    para_index,
                    control_index,
                } => (para_index, control_index),
                _ => continue,
            };
            {
                let para = match paragraphs.get(*para_index) {
                    Some(p) => p,
                    None => continue,
                };
                let ctrl = match para.controls.get(*control_index) {
                    Some(c) => c,
                    None => continue,
                };
                let common = match ctrl {
                    Control::Shape(s) => s.common(),
                    Control::Table(t) if !t.common.treat_as_char => &t.common,
                    Control::Picture(p) if !p.common.treat_as_char => &p.common,
                    _ => continue,
                };

                if col_area.width < body_area.width {
                    if let Some(bottom) = crate::renderer::float_placement::stored_square_top_band(
                        para, ctrl, body_area, self.dpi,
                    ) {
                        result.push((*para_index, bottom));
                        continue;
                    }
                }
                if !matches!(common.text_wrap, TextWrap::TopAndBottom) {
                    continue;
                }

                // 글자처럼 취급(인라인)은 LineSeg가 이미 높이를 포함하므로 예약 불필요
                if common.treat_as_char {
                    continue;
                }

                // vert=Para: 문단 상대 위치 표/도형은 shape_reserved 제외
                // 이 개체들은 앵커 문단의 y_offset에 따라 배치되므로
                // 미리 공간을 예약하면 y_offset이 이중으로 밀려남
                if matches!(common.vert_rel_to, crate::model::shape::VertRelTo::Para) {
                    continue;
                }

                // [#7696] 쪽·종이 기준 자리차지 그림·도형은 앵커 문단에서 점프하는 예약이 아니라
                // 세로 밴드로 계상한다 — 밴드 안에서 시작하는 문단만 밴드 아래로 간다
                // (`ObjectPlacementFrame::page_anchored_topbottom_band`, 조판과 같은 계산).
                if matches!(ctrl, Control::Picture(_) | Control::Shape(_)) {
                    continue;
                }

                // 수평 겹침 확인
                if !self.check_horizontal_overlap(common, col_area, body_area) {
                    continue;
                }

                // 하단 y 좌표 계산
                // Table: common.height는 실제 렌더링 높이(셀 콘텐츠 포함)보다 작을 수 있음
                // 셀 내 LINE_SEG 기반 실제 높이를 사용하여 보정
                let effective_common = if let Control::Table(t) = ctrl {
                    let measured_h = crate::renderer::float_placement::table_reserved_height_hu(t);
                    if measured_h > common.height {
                        let mut c = common.clone();
                        c.height = measured_h;
                        Some(c)
                    } else {
                        None
                    }
                } else {
                    None
                };
                let effective_ref = effective_common.as_ref().unwrap_or(common);
                let (bottom_y, shape_y) = if let Control::Table(table) = ctrl {
                    let (ref_y, ref_h) = match common.vert_rel_to {
                        VertRelTo::Page => (body_area.y, body_area.height),
                        VertRelTo::Paper => (0.0, self.current_page_height.get()),
                        VertRelTo::Para => unreachable!("문단 기준 표는 위에서 제외됨"),
                    };
                    let (top, bottom) =
                        crate::renderer::float_placement::absolute_table_vertical_geometry(
                            table,
                            ref_y,
                            ref_h,
                            hwpunit_to_px(effective_ref.height as i32, self.dpi),
                            self.dpi,
                        );
                    (bottom, top)
                } else {
                    self.calc_shape_bottom_y(ctrl, effective_ref, col_area, body_area)
                };

                // 본문 시작 근처만 고려 (페이지 하단 개체는 제외)
                let threshold_y = col_area.y + col_area.height / 3.0;
                if shape_y > threshold_y {
                    continue;
                }

                // 같은 앵커 문단에 여러 글상자가 있으면 최대 하단 y 사용
                if let Some(existing) = result.iter_mut().find(|(pi, _)| *pi == *para_index) {
                    if bottom_y > existing.1 {
                        existing.1 = bottom_y;
                    }
                } else {
                    result.push((*para_index, bottom_y));
                }
            }
        }

        result
    }

    /// [#6266] 양식 개체의 좌상단 좌표 — `calc_shape_bottom_y` 와
    /// `check_horizontal_overlap` 이 쓰는 것과 같은 기준·정렬 산식이다.
    fn form_object_origin(
        &self,
        common: &CommonObjAttr,
        col_area: &LayoutRect,
        body_area: &LayoutRect,
        paper_area: &LayoutRect,
        para_y: f64,
    ) -> (f64, f64) {
        let w = hwpunit_to_px(common.width as i32, self.dpi);
        let h = hwpunit_to_px(common.height as i32, self.dpi);
        let h_offset = hwpunit_to_px(common.horizontal_offset as i32, self.dpi);
        let v_offset = hwpunit_to_px(common.vertical_offset as i32, self.dpi);
        // 가장자리 정렬은 바깥 여백만큼 안쪽으로 들어간다. 2955289 실측:
        // margin.bottom=4252HU(42.5pt) 이고 한글이 이 개체를 용지 하단에서
        // 정확히 그만큼 위(788.5pt)에 둔다.
        let m_left = hwpunit_to_px(i32::from(common.margin.left), self.dpi);
        let m_right = hwpunit_to_px(i32::from(common.margin.right), self.dpi);
        let m_top = hwpunit_to_px(i32::from(common.margin.top), self.dpi);
        let m_bottom = hwpunit_to_px(i32::from(common.margin.bottom), self.dpi);

        let (ref_x, ref_w) = match common.horz_rel_to {
            HorzRelTo::Paper => (paper_area.x, paper_area.width),
            HorzRelTo::Page => (body_area.x, body_area.width),
            _ => (col_area.x, col_area.width),
        };
        let x = match common.horz_align.on_page(self.current_page_number.get()) {
            HorzAlign::Left | HorzAlign::Inside => ref_x + m_left + h_offset,
            HorzAlign::Center => ref_x + (ref_w - w) / 2.0 + h_offset,
            HorzAlign::Right | HorzAlign::Outside => ref_x + ref_w - m_right - w - h_offset,
        };

        let (ref_y, ref_h) = match common.vert_rel_to {
            VertRelTo::Paper => (paper_area.y, paper_area.height),
            VertRelTo::Page => (body_area.y, body_area.height),
            VertRelTo::Para => (para_y, (col_area.y + col_area.height - para_y).max(0.0)),
        };
        let y = match common.vert_align {
            VertAlign::Top | VertAlign::Inside => ref_y + m_top + v_offset,
            VertAlign::Center => ref_y + (ref_h - h) / 2.0 + v_offset,
            VertAlign::Bottom | VertAlign::Outside => ref_y + ref_h - m_bottom - h - v_offset,
        };
        (x, y)
    }

    /// TopAndBottom 개체의 하단 y 좌표와 상단 y 좌표를 계산 (pub(crate) — Task #901 Stage 8 flow-around)
    pub(crate) fn calc_shape_bottom_y(
        &self,
        control: &Control,
        common: &CommonObjAttr,
        col_area: &LayoutRect,
        body_area: &LayoutRect,
    ) -> (f64, f64) {
        use crate::model::shape::{VertAlign, VertRelTo};
        let v_offset = hwpunit_to_px(common.vertical_offset as i32, self.dpi);
        let shape_h = hwpunit_to_px(common.height as i32, self.dpi);
        let (ref_y, ref_h) = match common.vert_rel_to {
            VertRelTo::Paper => (0.0_f64, body_area.y + body_area.height + body_area.y),
            VertRelTo::Page => (body_area.y, body_area.height),
            VertRelTo::Para => (col_area.y, col_area.height),
        };
        let margin_top = if matches!(control, Control::Shape(_)) {
            hwpunit_to_px(
                crate::renderer::float_placement::topbottom_shape_top_margin_hu(common),
                self.dpi,
            )
        } else {
            0.0
        };
        let shape_y = margin_top
            + match common.vert_align {
                VertAlign::Top | VertAlign::Inside => ref_y + v_offset,
                VertAlign::Center => ref_y + (ref_h - shape_h) / 2.0 + v_offset,
                VertAlign::Bottom | VertAlign::Outside => ref_y + ref_h - shape_h - v_offset,
            };
        // 캡션의 간격과 실제 글줄 상자를 포함한 프레임 뒤에 본문 여백을 둔다.
        let frame_h = if let Control::Shape(shape) = control {
            captioned_shape_height_px(shape_h, &shape_caption_for_layout(shape), self.dpi)
        } else {
            shape_h
        };
        let margin_bottom = hwpunit_to_px(common.margin.bottom as i32, self.dpi);
        (shape_y + frame_h + margin_bottom, shape_y)
    }

    /// 다단 레이아웃에서 body_area 전체에 걸치는 TopAndBottom 개체의 예약 높이 계산
    /// 모든 단의 items를 순회하여 body_area 너비와 동일하거나 큰 개체만 반환
    /// [#7282] 쪽의 모든 단 항목에서, 가로 범위가 둘 이상의 단에 걸치는 비-TAC
    /// 자리차지(TopAndBottom) 개체의 틀 높이(높이 + 바깥 위·아래 여백, HU)를 모은다.
    /// 앵커 단을 가리지 않는다 — 한/글은 이 틀이 지나는 모든 단의 줄을 틀 아래로 밀어
    /// LINE_SEG.vertical_pos 에 저장한다. 문단 배치는 줄 사이 저장 점프가 이 높이와
    /// 같을 때만 그 저장 위치를 쓴다.
    pub(crate) fn collect_page_spanning_float_frames(
        &self,
        paragraphs: &[Paragraph],
        page_content: &super::super::pagination::PageContent,
        layout: &super::super::page_layout::PageLayoutInfo,
        styles: &ResolvedStyleSet,
    ) -> PageSpanningFloatFrames {
        let mut frames = PageSpanningFloatFrames::default();
        for col_content in &page_content.column_contents {
            let zone_layout = col_content.zone_layout.as_ref().unwrap_or(layout);
            if zone_layout.column_areas.len() < 2 {
                continue;
            }
            let col_idx = col_content.column_index as usize;
            let Some(col_area) = zone_layout.column_areas.get(col_idx) else {
                continue;
            };
            for item in &col_content.items {
                let (para_index, control_index) = match item {
                    PageItem::Shape {
                        para_index,
                        control_index,
                    }
                    | PageItem::Table {
                        para_index,
                        control_index,
                    } => (*para_index, *control_index),
                    _ => continue,
                };
                let Some(ctrl) = paragraphs
                    .get(para_index)
                    .and_then(|p| p.controls.get(control_index))
                else {
                    continue;
                };
                let (common, margin_top, margin_bottom) = match ctrl {
                    Control::Table(t) => (
                        &t.common,
                        i32::from(t.outer_margin_top),
                        i32::from(t.outer_margin_bottom),
                    ),
                    Control::Picture(p) => (
                        &p.common,
                        i32::from(p.common.margin.top),
                        i32::from(p.common.margin.bottom),
                    ),
                    Control::Shape(s) => (
                        s.common(),
                        i32::from(s.common().margin.top),
                        i32::from(s.common().margin.bottom),
                    ),
                    _ => continue,
                };
                if common.treat_as_char {
                    continue;
                }
                if let Control::Picture(picture) = ctrl {
                    if matches!(common.vert_rel_to, VertRelTo::Paper | VertRelTo::Page) {
                        let paper = LayoutRect {
                            x: 0.0,
                            y: 0.0,
                            width: layout.page_width,
                            height: layout.page_height,
                        };
                        let placement = crate::renderer::float_placement::ObjectPlacementFrame {
                            container: col_area,
                            column: col_area,
                            body: &zone_layout.body_area,
                            paper: &paper,
                            paragraph_y: col_area.y,
                            alignment: Alignment::Left,
                            dpi: self.dpi,
                            page_number: self.current_page_number.get(),
                        };
                        if let Some(exclusion) = placement.picture_exclusion(
                            picture,
                            &paragraphs[para_index],
                            control_index,
                            styles,
                        ) {
                            let spanned = zone_layout
                                .column_areas
                                .iter()
                                .filter(|area| {
                                    let left = px_to_hwpunit(area.x, self.dpi);
                                    let right = px_to_hwpunit(area.x + area.width, self.dpi);
                                    exclusion.horizontal.start < right
                                        && left < exclusion.horizontal.end
                                })
                                .count();
                            if spanned > 1 && !frames.square_exclusions.contains(&exclusion) {
                                frames.square_exclusions.push(exclusion);
                            }
                        }
                    }
                }
                if common.text_wrap != TextWrap::TopAndBottom {
                    continue;
                }
                let width_px = hwpunit_to_px(common.width as i32, self.dpi);
                let ctx = crate::renderer::float_placement::FloatPlacementContext::new(*col_area)
                    .with_body_area(zone_layout.body_area)
                    .with_paper_width(layout.page_width);
                let (left, right) = crate::renderer::float_placement::horizontal_range(
                    common, width_px, ctx, self.dpi,
                );
                let spanned = zone_layout
                    .column_areas
                    .iter()
                    .filter(|area| right > area.x + 0.5 && left < area.x + area.width - 0.5)
                    .count();
                if spanned < 2 {
                    continue;
                }
                let frame = (common.height as i32)
                    .saturating_add(margin_top)
                    .saturating_add(margin_bottom);
                if frame > 0 && !frames.topbottom_heights.contains(&frame) {
                    frames.topbottom_heights.push(frame);
                }
            }
        }
        frames
    }

    pub(crate) fn calculate_body_wide_shape_reserved(
        &self,
        paragraphs: &[Paragraph],
        column_contents: &[super::super::pagination::ColumnContent],
        body_area: &LayoutRect,
    ) -> Vec<(usize, f64)> {
        use crate::model::shape::TextWrap;

        let mut result: Vec<(usize, f64)> = Vec::new();

        for col_content in column_contents {
            for item in &col_content.items {
                let (para_index, control_index) = match item {
                    super::super::pagination::PageItem::Shape {
                        para_index,
                        control_index,
                    } => (para_index, control_index),
                    super::super::pagination::PageItem::Table {
                        para_index,
                        control_index,
                    } => (para_index, control_index),
                    _ => continue,
                };
                let para = match paragraphs.get(*para_index) {
                    Some(p) => p,
                    None => continue,
                };
                let ctrl = match para.controls.get(*control_index) {
                    Some(c) => c,
                    None => continue,
                };
                let common = match ctrl {
                    Control::Shape(s) => s.common(),
                    Control::Table(t) if !t.common.treat_as_char => &t.common,
                    Control::Picture(p) if !p.common.treat_as_char => &p.common,
                    _ => continue,
                };
                if let Some(bottom) = crate::renderer::float_placement::stored_square_top_band(
                    para, ctrl, body_area, self.dpi,
                ) {
                    result.push((*para_index, bottom));
                    continue;
                }
                if !matches!(common.text_wrap, TextWrap::TopAndBottom) || common.treat_as_char {
                    continue;
                }
                // body_area 너비의 80% 이상 차지하는 개체만 (2단에 걸치는 개체)
                let shape_w = hwpunit_to_px(common.width as i32, self.dpi);
                if shape_w < body_area.width * 0.8 {
                    continue;
                }
                let (bottom_y, shape_y) = if let Control::Table(table) = ctrl {
                    if let Some(advance) =
                        super::stored_leading_topbottom_advance(paragraphs, *para_index, table)
                            .filter(|_| {
                                col_content
                                    .items
                                    .first()
                                    .is_some_and(|item| item.para_index() == *para_index)
                            })
                    {
                        (
                            body_area.y + hwpunit_to_px(advance, self.dpi),
                            body_area.y
                                + hwpunit_to_px(
                                    crate::renderer::float_placement::signed_hwpunit(
                                        common.vertical_offset,
                                    ),
                                    self.dpi,
                                ),
                        )
                    } else if matches!(common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper) {
                        let (ref_y, ref_h) = if common.vert_rel_to == VertRelTo::Page {
                            (body_area.y, body_area.height)
                        } else {
                            (0.0, self.current_page_height.get())
                        };
                        let (top, bottom) =
                            crate::renderer::float_placement::absolute_table_vertical_geometry(
                                table,
                                ref_y,
                                ref_h,
                                hwpunit_to_px(common.height as i32, self.dpi),
                                self.dpi,
                            );
                        (bottom, top)
                    } else {
                        self.calc_shape_bottom_y(ctrl, common, body_area, body_area)
                    }
                } else {
                    self.calc_shape_bottom_y(ctrl, common, body_area, body_area)
                };
                // 머리말에만 있는 용지 기준 개체는 모든 단의 본문을 밀지 않는다.
                // 위 여백·캡션을 반영한 최종 프레임 끝으로 판정한다.
                if common.vert_rel_to == VertRelTo::Paper && bottom_y <= body_area.y {
                    continue;
                }
                let threshold_y = body_area.y + body_area.height / 3.0;
                if shape_y > threshold_y {
                    continue;
                }
                if let Some(existing) = result.iter_mut().find(|(pi, _)| *pi == *para_index) {
                    if bottom_y > existing.1 {
                        existing.1 = bottom_y;
                    }
                } else {
                    result.push((*para_index, bottom_y));
                }
            }
        }

        result
    }

    /// 개체가 단 영역과 수평으로 겹치는지 확인
    fn check_horizontal_overlap(
        &self,
        common: &CommonObjAttr,
        col_area: &LayoutRect,
        body_area: &LayoutRect,
    ) -> bool {
        use crate::model::shape::{HorzAlign, HorzRelTo};
        let h_offset = hwpunit_to_px(common.horizontal_offset as i32, self.dpi);
        let shape_w = hwpunit_to_px(common.width as i32, self.dpi);
        let (ref_x, ref_w) = match common.horz_rel_to {
            HorzRelTo::Paper => (0.0_f64, body_area.x + body_area.width + body_area.x),
            HorzRelTo::Page => (body_area.x, body_area.width),
            HorzRelTo::Column => (col_area.x, col_area.width),
            _ => (col_area.x, col_area.width),
        };
        let shape_x = match common.horz_align.on_page(self.current_page_number.get()) {
            HorzAlign::Left | HorzAlign::Inside => ref_x + h_offset,
            HorzAlign::Center => ref_x + (ref_w - shape_w) / 2.0 + h_offset,
            HorzAlign::Right | HorzAlign::Outside => ref_x + ref_w - shape_w - h_offset,
        };
        let shape_right = shape_x + shape_w;
        let col_right = col_area.x + col_area.width;
        shape_right >= col_area.x && shape_x <= col_right
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::paragraph::{CharShapeRef, LineSeg};
    use crate::renderer::style_resolver::{ResolvedCharStyle, ResolvedParaStyle};

    fn line_seg(text_start: u32, vertical_pos: i32) -> LineSeg {
        LineSeg {
            text_start,
            vertical_pos,
            line_height: 2000,
            text_height: 2000,
            baseline_distance: 1700,
            line_spacing: 1200,
            segment_width: 16856,
            tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
            ..Default::default()
        }
    }

    #[test]
    fn matrix_textbox_para_reflows_imported_lines_when_frame_width_changed() {
        let mut para = Paragraph {
            char_count: 2,
            text: "AB".to_string(),
            char_offsets: vec![0, 1],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![line_seg(0, 0), line_seg(1, 3200)],
            ..Default::default()
        };
        let mut styles = ResolvedStyleSet::default();
        styles.char_styles.push(ResolvedCharStyle {
            font_family: "Arial".to_string(),
            font_families: vec!["Arial".to_string(); 7],
            font_size: 20.0,
            ..Default::default()
        });
        styles.para_styles.push(ResolvedParaStyle::default());

        reflow_matrix_textbox_para(&mut para, 80.0, &styles, 96.0);

        assert_eq!(para.line_segs.len(), 1);
        assert_eq!(para.line_segs[0].text_start, 0);
        assert_eq!(para.line_segs[0].segment_width, px_to_hwpunit(80.0, 96.0));
    }
}
