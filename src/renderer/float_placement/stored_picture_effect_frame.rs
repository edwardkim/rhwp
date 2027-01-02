//! 글자처럼 취급한 그림의 바깥 그림자가 저장 줄에서 차지하는 틀.

use super::stored_cell_flow_picture::stored_caption_height_hu;
use crate::model::control::Control;
use crate::model::image::Picture;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::shape::CaptionDirection;
use crate::renderer::hwpunit_to_px;

/// 그림 틀에서 저장 줄 틀까지의 거리(HWPUNIT).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct StoredPictureEffectFrame {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    /// 그림 아래끝에서 아래 캡션의 첫 줄까지.
    pub caption_gap: f64,
}

impl StoredPictureEffectFrame {
    pub(crate) fn to_px(self, dpi: f64) -> Self {
        let px = |value: f64| value * hwpunit_to_px(7200, dpi) / 7200.0;
        Self {
            left: px(self.left),
            right: px(self.right),
            top: px(self.top),
            caption_gap: px(self.caption_gap),
        }
    }
}

/// 한/글은 그림자가 번지는 범위까지를 글자처럼 취급한 그림의 상자로 삼는다. 저장 줄 높이가
/// 그림·캡션에 그 범위를 더한 값일 때만 그림을 상자 안쪽에 놓는다.
///
/// - 테두리가 없으면 줄의 나머지 높이는 그림자 위·아래 범위의 합과 같다(정수 내림 오차 2HU).
/// - 굵은 테두리가 있으면 나머지 높이에 테두리 몫이 더 남는다. 그 몫은 사방에 같은 값이며,
///   그림 틀 밖으로 자란 테두리보다 작을 수 없고 테두리와 번짐 반경의 합을 넘지 않는다.
pub(crate) fn stored_picture_effect_frame(
    para: &Paragraph,
    control_index: usize,
    picture: &Picture,
) -> Option<StoredPictureEffectFrame> {
    if !picture.common.treat_as_char
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || !para.text.trim().is_empty()
    {
        return None;
    }
    let shadow = picture.outer_shadow().filter(|shadow| !shadow.inside)?;
    let line_index = crate::renderer::layout::control_line_seg_index(para, control_index)?;
    let line = para.line_segs.get(line_index)?;
    let shares_line = para.controls.iter().enumerate().any(|(index, control)| {
        index != control_index
            && is_inline_object(control)
            && crate::renderer::layout::control_line_seg_index(para, index) == Some(line_index)
    });
    if shares_line || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
        return None;
    }
    let caption = match &picture.caption {
        None => 0,
        Some(caption) => {
            let [text] = caption.paragraphs.as_slice() else {
                return None;
            };
            if caption.direction != CaptionDirection::Bottom {
                return None;
            }
            stored_caption_height_hu(text)?.checked_add(i32::from(caption.spacing))?
        }
    };
    let margin = &picture.common.margin;
    let (dx, dy) = shadow.offset_hu;
    let radius = shadow.radius_hu;
    let reach = |toward: f64| (radius + toward).max(0.0);
    let (left, right, top, bottom) = (reach(-dx), reach(dx), reach(-dy), reach(dy));
    let rest = f64::from(line.line_height)
        - f64::from(picture.common.height)
        - f64::from(i32::from(margin.top) + i32::from(margin.bottom) + caption)
        - top
        - bottom;
    let border = shadow.border_outset_hu;
    let border_share = if border == 0.0 {
        (rest.abs() <= 2.0).then_some(0.0)?
    } else {
        let share = rest / 2.0;
        (share >= border && share <= f64::from(picture.border_width) + radius).then_some(share)?
    };
    Some(StoredPictureEffectFrame {
        left: left + border_share,
        right: right + border_share,
        top: top + border_share,
        caption_gap: radius + border_share,
    })
}

fn is_inline_object(control: &Control) -> bool {
    match control {
        Control::Picture(picture) => picture.common.treat_as_char,
        Control::Shape(shape) => shape.common().treat_as_char,
        Control::Table(table) => table.common.treat_as_char,
        Control::Equation(equation) => equation.common.treat_as_char,
        Control::Form(_) => true,
        _ => false,
    }
}
