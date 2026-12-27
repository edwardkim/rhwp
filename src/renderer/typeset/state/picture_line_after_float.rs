//! 자리차지 그림과 글자처럼 놓인 그림을 함께 가진 빈 문단의 쪽 나눔.

use super::TypesetState;
use crate::model::{
    control::Control,
    paragraph::{LineSeg, Paragraph},
    shape::{TextWrap, VertAlign, VertRelTo},
};
use crate::renderer::{hwpunit_to_px, style_resolver::ResolvedStyleSet};

/// 떠 있는 그림과 그 아래로 밀리는 그림 줄의 높이.
struct FloatThenLine {
    float_control: usize,
    line_control: usize,
    /// 문단 시작에서 떠 있는 그림 아래 끝까지.
    float_end: f64,
    /// 글자처럼 놓인 그림이 정한 저장 줄의 높이와 줄 간격.
    line_height: f64,
    line_spacing: f64,
}

fn float_then_line(para: &Paragraph, spacing_before: f64, dpi: f64) -> Option<FloatThenLine> {
    let ([line], [Control::Picture(float), Control::Picture(inline)]) =
        (para.line_segs.as_slice(), para.controls.as_slice())
    else {
        return None;
    };
    let common = &float.common;
    let boxed = &inline.common;
    if !para.text.trim().is_empty()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || common.treat_as_char
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || float.caption.is_some()
        || !boxed.treat_as_char
        || inline.caption.is_some()
        // 저장 줄 상자가 글자처럼 놓인 그림 하나로 닫혀야 그 줄을 옮길 수 있다.
        || i64::from(line.line_height)
            != i64::from(boxed.height)
                + i64::from(boxed.margin.top)
                + i64::from(boxed.margin.bottom)
    {
        return None;
    }
    let offset = crate::renderer::float_placement::signed_hwpunit(common.vertical_offset).max(0);
    let (_, height) = crate::renderer::layout::picture_flow_frame_size_hu(float);
    let float_box =
        height + i32::from(common.margin.top) + i32::from(common.margin.bottom) + offset;
    Some(FloatThenLine {
        float_control: 0,
        line_control: 1,
        float_end: spacing_before + hwpunit_to_px(float_box, dpi),
        line_height: hwpunit_to_px(line.line_height, dpi),
        line_spacing: hwpunit_to_px(line.line_spacing.max(0), dpi),
    })
}

impl TypesetState {
    /// 자리차지 그림이 글줄을 밀어낸 자리가 쪽을 넘으면 그 줄만 다음 쪽 맨 위로 보낸다.
    ///
    /// 그림과 줄이 각각 한 쪽에 들어갈 때만 정한다. 둘이 한 쪽에 함께 들어가거나 어느 하나가
    /// 쪽보다 크면 `false` 를 돌려주고 기존 배치에 맡긴다.
    pub(in crate::renderer::typeset) fn place_picture_line_after_float(
        &mut self,
        para_index: usize,
        para: &Paragraph,
        styles: &ResolvedStyleSet,
        dpi: f64,
    ) -> bool {
        if self.data.col_count != 1
            || !self.data.visible_float_exclusions.is_empty()
            || !self.data.deferred_next_page_stored_frames.is_empty()
        {
            return false;
        }
        let style = styles.para_styles.get(para.para_shape_id as usize);
        let before = style.map_or(0.0, |style| style.spacing_before);
        let after = style.map_or(0.0, |style| style.spacing_after);
        let Some(plan) = float_then_line(para, before, dpi) else {
            return false;
        };
        let tolerance = dpi / 7200.0;
        let available = self.available_height() + tolerance;
        let fits_here = self.data.current_height + plan.float_end <= available;
        // 그림도 줄도 이 쪽 남은 자리에 못 들어가면 문단이 다음 쪽 맨 위에서 시작한다.
        let starts_next_page = !fits_here
            && self.data.current_height > 0.0
            && self.data.current_height + plan.line_height > available;
        let origin = if starts_next_page {
            0.0
        } else {
            self.data.current_height
        };
        if !(fits_here || starts_next_page)
            || plan.float_end > available
            || before + plan.line_height > available
            || origin + plan.float_end + plan.line_height <= available
        {
            return false;
        }
        self.ensure_page();
        if starts_next_page {
            self.advance_column_or_new_page();
        }
        let item = |control_index| super::super::PageItem::Shape {
            para_index,
            control_index,
        };
        self.data.current_items.push(item(plan.float_control));
        self.data.current_height = origin + plan.float_end;
        self.advance_column_or_new_page();
        self.data.current_items.push(item(plan.line_control));
        self.data.current_height = before + plan.line_height + plan.line_spacing + after;
        self.data.vpos_ladder_dirty = true;
        true
    }
}
