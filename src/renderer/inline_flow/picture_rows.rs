//! 저장 줄이 없는 글자처럼 그림을 공통 물리 줄 결과에 연결한다.

use crate::model::{
    control::{Control, Equation},
    image::Picture,
    paragraph::Paragraph,
    shape::{Caption, CaptionDirection, CommonObjAttr, ShapeObject},
};
use crate::renderer::style_resolver::{ResolvedParaStyle, ResolvedStyleSet};
use crate::renderer::{
    composer::{
        captioned_shape_height_px, inline_picture_ascent_ratio, inline_picture_size_hu,
        shape_caption_for_layout,
    },
    hwpunit_to_px,
};

use super::{InlineFlowBox, InlineFlowContent};

/// 글자가 없어도 문단 끝의 글자모양은 그림 줄의 기준선과 캐럿을 소유한다.
/// 같은 폭0 상자를 측정·paint에 전달해 그림 높이를 글자 크기로 오인하지 않는다.
pub(super) fn empty_host_text_box(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    style: &ResolvedParaStyle,
    dpi: f64,
) -> Option<InlineFlowBox> {
    if !para.text.is_empty() {
        return None;
    }
    let shape = crate::renderer::composer::find_active_char_shape(&para.char_shapes, u32::MAX);
    let size = styles.char_styles.get(shape as usize)?.font_size;
    let metrics = crate::renderer::composer::frame_metrics_for_line(
        size,
        size,
        style.line_spacing_type,
        style.line_spacing,
        dpi,
    );
    let height = hwpunit_to_px(metrics.line_height, dpi);
    Some(InlineFlowBox {
        content: InlineFlowContent::Text {
            range: 0..0,
            style: shape,
            lang: 0,
            alignment_baseline: (style.vertical_alignment != 0)
                .then(|| height * inline_picture_ascent_ratio(style.vertical_alignment)),
        },
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height,
        baseline: hwpunit_to_px(metrics.baseline_distance, dpi),
    })
}

pub(crate) fn supports_picture_rows(para: &Paragraph) -> bool {
    crate::renderer::para_has_no_stored_line_segs(para)
        && !para.text.contains('\t')
        && para.controls.iter().any(|c| {
            matches!(c,
            Control::Picture(p) if p.common.treat_as_char)
        })
        && para.controls.iter().all(|c| match c {
            // 캡션의 줄 구성과 배치는 기존 캡션 소유자에 남긴다.
            Control::Picture(p) => p.common.treat_as_char && p.caption.is_none(),
            Control::Shape(_) => super::floating_shapes::supported(c),
            Control::SectionDef(_)
            | Control::ColumnDef(_)
            | Control::PageNumberPos(_)
            | Control::PageNumCtrl(_) => true,
            _ => false,
        })
}

pub(super) fn picture_box(
    picture: &Picture,
    control: usize,
    style: &ResolvedParaStyle,
    dpi: f64,
) -> InlineFlowBox {
    let size = inline_picture_size_hu(picture);
    object_box(&picture.common, size, &picture.caption, control, style, dpi)
}

/// 글자처럼 취급한 도형의 줄 상자. 도형은 등록된 자리를 읽는 기존 도형 출력이 그린다.
pub(super) fn shape_box(
    shape: &ShapeObject,
    control: usize,
    style: &ResolvedParaStyle,
    dpi: f64,
) -> InlineFlowBox {
    let common = shape.common();
    let size = (common.width as i32, common.height as i32);
    let caption = shape_caption_for_layout(shape);
    object_box(common, size, &caption, control, style, dpi)
}

/// 캡션은 개체와 같은 줄 상자에 든다. 위·아래 캡션은 높이를, 옆 캡션은 폭을 늘린다.
fn object_box(
    common: &CommonObjAttr,
    (width, height): (i32, i32),
    caption: &Option<Caption>,
    control: usize,
    style: &ResolvedParaStyle,
    dpi: f64,
) -> InlineFlowBox {
    let margin = &common.margin;
    let left = hwpunit_to_px(i32::from(margin.left), dpi);
    let right = hwpunit_to_px(i32::from(margin.right), dpi);
    let top = hwpunit_to_px(i32::from(margin.top), dpi);
    let bottom = hwpunit_to_px(i32::from(margin.bottom), dpi);
    let (caption_width, caption_height) = match caption {
        Some(side) if side.paragraphs.is_empty() => (0.0, 0.0),
        Some(side)
            if matches!(
                side.direction,
                CaptionDirection::Left | CaptionDirection::Right
            ) =>
        {
            let width = side.width as i32 + i32::from(side.spacing);
            (hwpunit_to_px(width, dpi), 0.0)
        }
        _ => (0.0, captioned_shape_height_px(0.0, caption, dpi)),
    };
    let height = hwpunit_to_px(height, dpi) + top + bottom + caption_height;
    let ascent = inline_picture_ascent_ratio(style.vertical_alignment);
    InlineFlowBox {
        content: InlineFlowContent::Picture {
            control,
            margin_left: left,
            margin_top: top,
            affect_line_spacing: common.affect_line_spacing,
        },
        x: 0.0,
        y: 0.0,
        width: hwpunit_to_px(width, dpi) + left + right + caption_width,
        height,
        baseline: height * ascent,
    }
}

/// 글자처럼 취급한 수식의 줄 상자. 높이와 기준선은 일반 글줄의 수식과 같은 값이다.
pub(super) fn equation_box(equation: &Equation, control: usize, dpi: f64) -> InlineFlowBox {
    let parts = crate::renderer::equation::paint_parts(equation, dpi);
    let stored = crate::renderer::equation::flow_height_hwp(equation) as i32;
    let metrics = crate::renderer::equation::inline_box::horizontal_metrics(equation);
    InlineFlowBox {
        content: InlineFlowContent::Picture {
            control,
            margin_left: metrics.content_origin_x(0.0, dpi),
            margin_top: 0.0,
            affect_line_spacing: false,
        },
        x: 0.0,
        y: 0.0,
        width: hwpunit_to_px(metrics.occupied_width_hwp(), dpi),
        height: if stored > 0 {
            hwpunit_to_px(stored, dpi)
        } else {
            parts.layout_box.height
        },
        baseline: crate::renderer::equation::inline_baseline_px(equation, &parts.layout_box, dpi),
    }
}
