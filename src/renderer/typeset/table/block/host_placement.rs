//! Read-only occupied-band constraint shared by whole and split placement.
use crate::renderer::{
    float_placement::ParagraphFloatPlacement,
    typeset::{hwpunit_to_px, TypesetState},
};

/// 표가 빈 호스트 줄 앞에 놓이면 앞 점유 끝·표 바깥 상자·뒤 저장 줄이 모두 닫힌다.
pub(super) fn saved_table_before_whitespace_line(
    host: &crate::model::paragraph::Paragraph,
    next: &crate::model::paragraph::Paragraph,
    table: &crate::model::table::Table,
    previous_bottom_hu: i64,
    measured_height: f64,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::{control::Control, paragraph::ColumnBreakType, shape::VertAlign};
    use crate::renderer::{
        float_placement::{is_para_topbottom_float, ParagraphFloatFlow},
        px_to_hwpunit,
        typeset::is_synthetic_line_seg,
    };
    let [line] = host.line_segs.as_slice() else {
        return None;
    };
    let next_line = next.line_segs.first()?;
    if host.text.is_empty()
        || !host.text.trim().is_empty()
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || !next.controls.is_empty()
        || [host, next].iter().any(|para| {
            para.column_type != ColumnBreakType::None
                || para.stored_text_partition_is_dirty()
                || para.cell_format_vpos_dirty
                || para.source_line_seg_vertical_pos.is_some()
        })
        || [line, next_line].iter().any(|line| {
            is_synthetic_line_seg(line) || line.line_height <= 0 || line.line_spacing < 0
        })
        || line.segment_width <= 0
        || !is_para_topbottom_float(&table.common)
        || !table.common.flow_with_text
        || table.common.vert_align != VertAlign::Top
        || table.common.vertical_offset != 0
        || table.caption.is_some()
        || table.outer_margin_top < 0
        || table.outer_margin_bottom < 0
        || !measured_height.is_finite()
        || table.common.height == 0
        || i64::from(px_to_hwpunit(measured_height, dpi)) != i64::from(table.common.height)
    {
        return None;
    }
    let host_style = styles.para_styles.get(host.para_shape_id as usize)?;
    let next_style = styles.para_styles.get(next.para_shape_id as usize)?;
    let line_top = i64::from(line.vertical_pos);
    let next_top = line_top
        + i64::from(line.line_height)
        + i64::from(line.line_spacing)
        + i64::from(px_to_hwpunit(host_style.spacing_after, dpi))
        + i64::from(px_to_hwpunit(next_style.spacing_before, dpi));
    let table_top =
        line_top - i64::from(table.common.height) - i64::from(table.outer_margin_bottom);
    let outer_top = table_top - i64::from(table.outer_margin_top);
    if outer_top < 0
        || (outer_top - previous_bottom_hu).abs() > 2
        || (next_top - i64::from(next_line.vertical_pos)).abs() > 2
    {
        return None;
    }
    let to_px = |value: i64| value as f64 * dpi / 7200.0;
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y: to_px(outer_top),
        stored_host_origin: Some(to_px(line_top)),
        stored_successor_line_origin: Some(to_px(i64::from(next_line.vertical_pos))),
        table_left: None,
        table_top: to_px(table_top),
        occupied_bottom: to_px(line_top),
    })
}

/// 앞 어울림 표의 끝 조각 옆에 저장된 빈 앵커 줄이 부르는 자리차지 표의 첫 조각 자리.
///
/// 표의 세로 오프셋은 저장 앵커 줄에서 잰다. 앵커 줄이 앞 표 옆에 있으면 그 오프셋은 앞 표와
/// 겹치는 구간에서 이미 쓰였으므로, 앞 표 바깥 상자 아래끝에서 다시 더하지 않는다.
/// 앵커 + 오프셋이 그 아래끝보다 낮으면 저장 자리가 그대로 이긴다.
pub(super) fn table_anchored_beside_square_tail(
    st: &TypesetState,
    paragraphs: &[crate::model::paragraph::Paragraph],
    para: &crate::model::paragraph::Paragraph,
    table: &crate::model::table::Table,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::{control::Control, shape::TextWrap, shape::VertAlign};
    use crate::renderer::{
        float_placement::{is_para_topbottom_float, signed_hwpunit, ParagraphFloatFlow},
        pagination::PageItem,
        typeset::is_synthetic_line_seg,
    };
    if !st.following_wrap_active()
        || st.following_wrap_is_derived()
        || !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
        || st.profile.session_edited()
        || st.current_zone_y_offset.abs() >= f64::EPSILON
    {
        return None;
    }
    let band = st.following_wrap_band();
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    let offset = signed_hwpunit(table.common.vertical_offset);
    if !para.text.is_empty()
        || !matches!(para.controls.as_slice(), [Control::Table(_)])
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || is_synthetic_line_seg(line)
        || line.column_start != band.cs
        || line.segment_width != band.sw
        || !is_para_topbottom_float(&table.common)
        || table.common.vert_align != VertAlign::Top
        || table.caption.is_some()
        || offset <= 0
    {
        return None;
    }
    // 흐름이 앞 표의 끝 조각을 이미 소비했을 때만 현재 펜이 그 표의 아래끝이다.
    let tail_consumed = st.current_items.iter().any(|item| {
        matches!(item, PageItem::PartialTable { para_index, is_continuation: true, .. }
            if *para_index == band.anchor_para)
    });
    let square =
        paragraphs
            .get(band.anchor_para)?
            .controls
            .iter()
            .find_map(|control| match control {
                Control::Table(t)
                    if !t.common.treat_as_char
                        && matches!(t.common.text_wrap, TextWrap::Square) =>
                {
                    Some(t)
                }
                _ => None,
            })?;
    let anchor = hwpunit_to_px(
        line.vertical_pos
            .checked_sub(st.vpos_page_base.unwrap_or(0))?,
        dpi,
    );
    if !tail_consumed || anchor < 0.0 || anchor + 0.5 >= st.current_height {
        return None;
    }
    let square_bottom =
        st.current_height + hwpunit_to_px(i32::from(square.outer_margin_bottom).max(0), dpi);
    let table_top = (anchor + hwpunit_to_px(offset, dpi)).max(square_bottom)
        + hwpunit_to_px(i32::from(table.outer_margin_top).max(0), dpi);
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y: st.current_height,
        stored_host_origin: None,
        stored_successor_line_origin: None,
        table_left: None,
        table_top,
        occupied_bottom: table_top,
    })
}

pub(in crate::renderer::typeset) struct HostPlacementConstraint<'a> {
    pub(in crate::renderer::typeset) table: &'a crate::model::table::Table,
    pub(in crate::renderer::typeset) has_preceding_coanchored_float: bool,
    /// [#9673] 앞 빈 앵커 자리차지 표의 저장 사다리가 이 문단 첫 줄을 그 바깥 상자 아래끝에 두었을 때
    /// 그 아래끝(단 상대 px). 흐름은 문단 윗변(아래끝 − 앞 간격)에 있지만 자리차지 개체의 바깥
    /// 상자는 앞 상자와 겹치지 않는다. typeset 은 표 띠를 배제 목록에 등록하지 않으므로 여기서 넘긴다.
    pub(in crate::renderer::typeset) closed_previous_box_bottom: Option<f64>,
    pub(in crate::renderer::typeset) dpi: f64,
}
impl HostPlacementConstraint<'_> {
    pub(in crate::renderer::typeset) fn constrain(
        &self,
        mut placement: ParagraphFloatPlacement,
        st: &TypesetState,
    ) -> ParagraphFloatPlacement {
        let table = self.table;
        let has_preceding_coanchored_float = self.has_preceding_coanchored_float;
        if table.common.allow_overlap {
            return placement;
        }
        let outer_top = hwpunit_to_px(table.outer_margin_top as i32, self.dpi);
        // A zero-offset co-anchored float consumes flow without adding a
        // visible exclusion. Preserve that occupied floor before publishing
        // a final placement; consulting only the exclusion list loses it.
        if has_preceding_coanchored_float {
            let shift = (st.current_height + outer_top - placement.table_top).max(0.0);
            placement.table_top += shift;
            placement.occupied_bottom += shift;
        }
        // 흐름이 소유한 같은 앵커의 표 상자는 현재 커서에서 배치한다.
        // 본문 배제 띠는 글줄의 수용 조건이며 앞 문단의 떠 있는 표와
        // 이 흐름 표의 물리 충돌을 입증하지 않는다.
        if matches!(
            placement.flow,
            crate::renderer::float_placement::ParagraphFloatFlow::CoanchoredTable
        ) {
            return placement;
        }
        // 대구고등학교 가정통신문 41161219: 앞 간격 200·오프셋 0 의 뒤 표 위 괘선은 앞 상자 아래끝
        // 7782 + 위 여백 141(한/글 2024 Print 219px). #9673 은 오프셋 2866 이 앞 간격보다 커서 불변.
        let previous_box = self
            .closed_previous_box_bottom
            .filter(|bottom| bottom.is_finite())
            .map(|bottom| st.current_height.min(bottom)..bottom + outer_top);
        placement.clear_occupied_bands(
            st.visible_float_exclusions
                .iter()
                .map(|zone| zone.top..zone.bottom + outer_top)
                .chain(previous_box),
        )
    }
}
