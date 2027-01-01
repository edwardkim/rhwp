//! 셀 문단의 흐름 앞 간격과 저장 프레임의 물리 앞 띠를 구분한다.

use crate::model::paragraph::Paragraph;

/// 저장 줄 없는 도형 전용 문단도 정렬할 원본 글자 줄 상자를 소유한다.
/// 도형의 오프셋·높이와 더하지 않고 같은 원점의 큰 띠를 선택할 때만 쓴다.
/// 실제 글자·다른 흐름 개체·저장 줄은 기존 측정에 맡긴다.
pub(crate) fn unstored_shape_anchor_line_height(
    para: &Paragraph,
    styles: &super::style_resolver::ResolvedStyleSet,
) -> Option<f64> {
    use crate::model::control::Control;
    if !super::para_has_no_stored_line_segs(para)
        || !para
            .text
            .chars()
            .all(|ch| ch.is_whitespace() || ch.is_control() || ch == '\u{fffc}')
        || !para.controls.iter().any(|control| {
            matches!(control,
            Control::Shape(shape) if !shape.common().treat_as_char)
        })
        || !para.controls.iter().all(|control| {
            matches!(control, Control::Shape(shape) if !shape.common().treat_as_char)
                || super::composer::control_is_width_neutral_marker(control)
        })
    {
        return None;
    }
    para.char_shapes
        .first()
        .and_then(|shape| styles.char_styles.get(shape.char_shape_id as usize))
        .map(|style| style.font_size)
        .filter(|height| height.is_finite() && *height > 0.0)
}

/// 저장 첫 줄은 앞 간격을 이미 원점에 품는다. 흐름에서 다시 더하지 않아도
/// 그 띠가 차지하는 공간은 셀 높이와 첫 분할 유닛에 포함해야 한다.
pub(crate) struct CellParagraphBefore {
    pub flow_before: f64,
    pub stored_lead: f64,
}

impl CellParagraphBefore {
    pub fn occupied_before(&self) -> f64 {
        self.flow_before + self.stored_lead
    }

    /// A floating paragraph anchor precedes its saved text lead. The same lead
    /// is reserved by text layout; adding it to the floating frame counts it twice.
    pub fn stored_anchor_top(&self, first_text_top: f64) -> f64 {
        first_text_top - self.stored_lead
    }
}

pub(crate) fn paragraph_before(
    para: &Paragraph,
    para_index: usize,
    spacing_before: f64,
    dpi: f64,
) -> CellParagraphBefore {
    let flow_before = super::cell_paragraph_spacing_before(para, para_index, spacing_before);
    let stored_lead = if para_index == 0 && !super::para_has_no_stored_line_segs(para) {
        super::cell_first_para_stored_lead(para, spacing_before, dpi)
    } else {
        0.0
    };
    CellParagraphBefore {
        flow_before,
        stored_lead,
    }
}

/// 저장 줄이 없는 순수 텍스트 셀은 앞 간격을 흐름에서 소유한다.
/// 자체 배치 상자가 없는 메타데이터도 같은 텍스트 흐름에 속한다.
/// 그림/표 등 별도 배치 상자를 소유하는 호스트는 이 텍스트 경로에 합치지 않는다.
/// 수용·측정의 paragraph_before와 실제 첫 글줄이 동일한 값을 소비한다.
pub(crate) fn plain_text_before(
    para: &Paragraph,
    para_index: usize,
    spacing_before: f64,
    dpi: f64,
) -> Option<CellParagraphBefore> {
    (para
        .controls
        .iter()
        .all(super::composer::control_is_width_neutral_marker)
        && super::para_has_no_stored_line_segs(para))
    .then(|| paragraph_before(para, para_index, spacing_before, dpi))
}

/// 글 없는 문단의 자리차지 표는 문단 윗변에서 시작하고, 그 문단의 저장 줄은 앞 간격만큼
/// 아래에 적힌다. 다음 문단의 저장 첫 줄이 표의 바깥 상자 아래끝과 같으면 그 줄은
/// 앞 간격 없이 상자 바로 아래에서 시작한다. 표 높이를 다시 재도 간격의 소유는 같다.
pub(crate) fn stored_float_from_paragraph_top_ends_at_successor(
    paragraphs: &[Paragraph],
    index: usize,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> bool {
    use super::float_placement::{is_para_topbottom_float, signed_hwpunit};
    use crate::model::{control::Control, paragraph::LineSeg, shape::VertAlign};
    let Some([host, next]) = index
        .checked_sub(1)
        .and_then(|start| paragraphs.get(start..=index))
    else {
        return false;
    };
    let ([Control::Table(child)], [line], Some(successor)) = (
        host.controls.as_slice(),
        host.line_segs.as_slice(),
        next.line_segs.first(),
    ) else {
        return false;
    };
    let before = styles
        .para_styles
        .get(host.para_shape_id as usize)
        .map_or(0, |style| super::px_to_hwpunit(style.spacing_before, dpi));
    let offset = signed_hwpunit(child.common.vertical_offset);
    before > 0
        && host.text.trim().is_empty()
        && is_para_topbottom_float(&child.common)
        && child.common.vert_align == VertAlign::Top
        && offset >= 0
        && child.caption.is_none()
        && [host, next]
            .into_iter()
            .all(|para| !para.stored_text_partition_is_dirty() && !para.cell_format_vpos_dirty)
        && [line, successor].into_iter().all(|row| {
            row.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && row.vertical_pos >= before
        })
        && [
            offset,
            i32::from(child.outer_margin_top),
            signed_hwpunit(child.common.height),
            i32::from(child.outer_margin_bottom),
        ]
        .into_iter()
        .try_fold(line.vertical_pos - before, |end, band| {
            end.checked_add(band)
        })
        .is_some_and(|end| end > line.vertical_pos && end == successor.vertical_pos)
}

/// 저장 줄 없는 단일 셀 안에서 자리 차지 표와 마지막 빈 줄이 개체 높이를
/// 정확히 채우면 두 상자 사이에는 별도 문단 앞 간격이 없다. 분할된
/// 첫 조각의 선언에는 자식과 여백만 있고 빈 줄은 마지막 조각이 소유한다.
/// 자식 높이는 재조판 결과를 쓰고 원본 높이는 간격의 소유 판정에만 사용한다.
pub(crate) fn nested_closing_line_fills_frame(
    table: &crate::model::table::Table,
    cell: &crate::model::table::Cell,
    index: usize,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> bool {
    use crate::model::control::Control;
    if !cell.dirty_flag
        && stored_float_from_paragraph_top_ends_at_successor(&cell.paragraphs, index, styles, dpi)
    {
        return true;
    }
    if index != 1 || table.row_count != 1 || table.col_count != 1 {
        return false;
    }
    let [host, closing] = cell.paragraphs.as_slice() else {
        return false;
    };
    if !closing.text.is_empty()
        || !closing.controls.is_empty()
        || !super::para_has_no_stored_line_segs(closing)
        || closing.cell_format_vpos_dirty
        || closing.stored_text_partition_is_dirty()
        || super::float_placement::reflow_block_table_host_occupied_height(host, 0.0, 0.0).is_none()
    {
        return false;
    }
    let mut children = host.controls.iter().filter_map(|control| match control {
        Control::Table(child) => Some(child),
        _ => None,
    });
    let Some(child) = children.next() else {
        return false;
    };
    if children.next().is_some() || child.common.height == 0 {
        return false;
    }
    let Some(line) = super::float_placement::reflow_host_line_height(closing, styles, dpi, true)
    else {
        return false;
    };
    let occupied = i64::from(child.common.height)
        + i64::from(child.outer_margin_top)
        + i64::from(child.outer_margin_bottom)
        + i64::from(cell.effective_vertical_padding_hu(&table.padding));
    let remaining = i64::from(table.common.height) - occupied;
    remaining == i64::from(super::px_to_hwpunit(line, dpi))
        || (remaining == 0
            && child.layout_page_break() == crate::model::table::TablePageBreak::RowBreak)
}

pub(crate) fn occupied_cell_before(
    table: &crate::model::table::Table,
    cell: &crate::model::table::Cell,
    para: &Paragraph,
    index: usize,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> f64 {
    let before = styles
        .para_styles
        .get(para.para_shape_id as usize)
        .map_or(0.0, |style| style.spacing_before);
    if before > 0.0 && nested_closing_line_fills_frame(table, cell, index, styles, dpi) {
        return 0.0;
    }
    paragraph_before(para, index, before, dpi).occupied_before()
}
