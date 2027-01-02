//! 첫 저장 글줄의 앞 간격을 측정과 실제 배치의 같은 쪽 원점으로 해석한다.

use crate::model::{control::Control, paragraph::Paragraph};
use crate::renderer::{hwpunit_to_px, style_resolver::ResolvedStyleSet};

pub(crate) mod initial_column_band;

/// 문단 기준 위·아래 배치 그림은 본문 밴드를 따로 점유할 수 있다.
/// 글앞/글뒤 개체는 그려져도 본문 글줄의 앞 간격을 대체하지 않는다.
fn has_paragraph_float_graphic(paragraph: &Paragraph) -> bool {
    use crate::model::shape::{TextWrap, VertRelTo};
    paragraph.controls.iter().any(|control| {
        let common = match control {
            Control::Shape(shape) => shape.common(),
            Control::Picture(picture) => &picture.common,
            _ => return false,
        };
        !common.treat_as_char
            && common.text_wrap == TextWrap::TopAndBottom
            && common.vert_rel_to == VertRelTo::Para
    })
}

/// 일반 그림의 바깥 아래끝을 원본 본문 좌표계에서 잰다.
/// 회전·전단·캡션이 있으면 개체 공통 높이만으로 끝을 인증할 수 없다.
pub(crate) fn stored_picture_bottom_in_body_hu(
    host: &crate::model::paragraph::Paragraph,
    control_index: usize,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    body_top: f64,
    dpi: f64,
) -> Option<i64> {
    use crate::model::{
        control::Control,
        paragraph::LineSeg,
        shape::{TextWrap, VertAlign, VertRelTo},
    };
    use crate::renderer::px_to_hwpunit;

    let [line] = host.line_segs.as_slice() else {
        return None;
    };
    let Control::Picture(picture) = host.controls.get(control_index)? else {
        return None;
    };
    let common = &picture.common;
    let transform = &picture.shape_attr;
    if host.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || host.source_line_seg_vertical_pos.is_some()
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.line_height <= 0
        || common.treat_as_char
        || common.vert_align != VertAlign::Top
        || !matches!(common.text_wrap, TextWrap::TopAndBottom | TextWrap::Square)
        || common.height == 0
        || common.height > i32::MAX as u32
        || common.height != transform.current_height
        || common.vertical_offset > i32::MAX as u32
        || common.margin.top < 0
        || common.margin.bottom < 0
        || picture.caption.is_some()
        || transform.rotation_angle != 0
        || transform.render_b != 0.0
        || transform.render_c != 0.0
        || transform.render_ty != 0.0
    {
        return None;
    }
    let origin = match common.vert_rel_to {
        VertRelTo::Para if common.text_wrap == TextWrap::TopAndBottom => {
            let spacing = styles
                .para_styles
                .get(host.para_shape_id as usize)?
                .spacing_before;
            i64::from(line.vertical_pos) - i64::from(px_to_hwpunit(spacing, dpi))
        }
        VertRelTo::Paper => -i64::from(px_to_hwpunit(body_top, dpi)),
        _ => return None,
    };
    Some(
        origin
            + i64::from(common.vertical_offset)
            + i64::from(common.margin.top)
            + i64::from(common.height)
            + i64::from(common.margin.bottom),
    )
}

/// 쪽 기준 그림의 완전한 바깥 상자가 두 번째 저장 문단의 첫 줄을 닫으면
/// 첫 줄 vpos에는 앞 간격이 들어 있으며 본문 원점은 0이다.
pub(crate) fn stored_first_paper_picture_is_page_relative(
    first: &Paragraph,
    next: Option<&Paragraph>,
    styles: &ResolvedStyleSet,
    body_top: f64,
    dpi: f64,
) -> bool {
    use crate::model::{
        paragraph::LineSeg,
        shape::{TextWrap, VertRelTo},
    };
    let [Control::Picture(picture)] = first.controls.as_slice() else {
        return false;
    };
    let Some(next) = next else { return false };
    let Some(line) = next.line_segs.first() else {
        return false;
    };
    let Some(first_line) = first.line_segs.first() else {
        return false;
    };
    let Some(style) = styles.para_styles.get(first.para_shape_id as usize) else {
        return false;
    };
    picture.common.vert_rel_to == VertRelTo::Paper
        && picture.common.text_wrap == TextWrap::TopAndBottom
        && style.spacing_before > 0.0
        && first_line.vertical_pos == crate::renderer::px_to_hwpunit(style.spacing_before, dpi)
        && next.controls.is_empty()
        && !next.stored_text_partition_is_dirty()
        && !next.cell_format_vpos_dirty
        && next.source_line_seg_vertical_pos.is_none()
        && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && line.line_height > 0
        && stored_picture_bottom_in_body_hu(first, 0, styles, body_top, dpi)
            .is_some_and(|bottom| (bottom - i64::from(line.vertical_pos)).abs() <= 2)
}

/// 쪽 첫 글 문단이 품은 쪽·종이 기준 자리차지 개체의 띠 바로 아래에 첫 줄이 저장됐는가.
/// 그 vpos 는 쪽 원점이 아니라 본문 위끝에서 잰 자리이므로 뒤 문단의 원점은 0이다
/// (문서 #744 5쪽: 첫 줄 3668HU = 종이 오프셋 7654 + 높이 4801 + 아래 여백 2835 − 본문 위 11622).
pub(crate) fn stored_opening_line_follows_page_band(
    first: &Paragraph,
    frame: &crate::renderer::float_placement::ObjectPlacementFrame<'_>,
) -> bool {
    use crate::model::paragraph::LineSeg;
    let Some(line) = first.line_segs.first() else {
        return false;
    };
    if first.stored_text_partition_is_dirty()
        || first.cell_format_vpos_dirty
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.vertical_pos <= 0
    {
        return false;
    }
    let origin = frame.column.y + hwpunit_to_px(line.vertical_pos, frame.dpi);
    first
        .controls
        .iter()
        .filter_map(|control| frame.page_anchored_topbottom_band(control))
        .map(|(_, bottom)| bottom)
        .reduce(f64::max)
        .is_some_and(|bottom| (bottom - origin).abs() <= 2.0 * frame.dpi / 7200.0)
}

/// 빈 host 줄이 띠에 흡수된([`crate::renderer::empty_host_line_absorbed_by_topbottom_float`])
/// 문단 기준 자리차지 그림 하나가 소유하는 바깥 상자의 끝(px, 문단 시작 기준).
/// 배치 `layout_body_picture` 와 같이 상자는 문단 시작 + 세로 오프셋에서 시작하고
/// 위 여백 · 캡션을 포함한 그림 · 아래 여백을 차지한다. 조판의 흡수 반환도 같은 상자를 쓴다.
fn absorbed_picture_frame_end_px(paragraph: &Paragraph, dpi: f64) -> Option<f64> {
    use crate::model::shape::VertAlign;
    let [Control::Picture(picture)] = paragraph.controls.as_slice() else {
        return None;
    };
    let common = &picture.common;
    let offset = crate::renderer::float_placement::signed_hwpunit(common.vertical_offset);
    if !crate::renderer::empty_host_line_absorbed_by_topbottom_float(paragraph, common)
        || !matches!(common.vert_align, VertAlign::Top)
        || paragraph.stored_text_partition_is_dirty()
        || paragraph.cell_format_vpos_dirty
    {
        return None;
    }
    Some(
        hwpunit_to_px(offset, dpi)
            + hwpunit_to_px(common.margin.top as i32, dpi)
            + crate::renderer::composer::captioned_picture_height_px(picture, dpi)
            + hwpunit_to_px(common.margin.bottom as i32, dpi),
    )
}

/// 문단 기준 자리차지 표가 소유하는 완전한 바깥 프레임의 끝.
/// 저장 쪽 원점과 다음 문단의 전진을 확인하는 두 경로가 같은 프레임을 사용한다.
fn paragraph_float_frame_end_hu(paragraph: &Paragraph) -> Option<i64> {
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    let [Control::Table(table)] = paragraph.controls.as_slice() else {
        return None;
    };
    if table.common.treat_as_char
        || !table.common.flow_with_text
        || table.common.allow_overlap
        || table.caption.is_some()
        || table.common.text_wrap != TextWrap::TopAndBottom
        || table.common.vert_rel_to != VertRelTo::Para
        || table.common.vert_align != VertAlign::Top
        || table.common.height == 0
        || table.common.height >= 0x8000_0000
        || (table.common.vertical_offset as i32) < 0
        || paragraph.stored_text_partition_is_dirty()
        || paragraph.cell_format_vpos_dirty
    {
        return None;
    }
    Some(
        i64::from(table.common.vertical_offset)
            + i64::from(table.common.height)
            + i64::from(table.outer_margin_top)
            + i64::from(table.outer_margin_bottom),
    )
}

/// 제어 전용 문단에서 실제 인라인 개체가 저장 줄 하나를 소유하고,
/// 그 줄이 개체의 완전한 바깥 상자를 보존하는지 확인한다.
///
/// 저장 사다리는 두 형태를 받는다. (1) 개체가 겹친 마지막 줄을 소유하는 겹침 사다리(#6797).
/// (2) 개체 줄 뒤의 빈 줄이 앞 줄 끝(vpos + lh + ls)에서 정확히 이어지는 닫힌 사다리(#10066:
/// 구역 첫 문단의 제목 묶음 줄 vpos 500·lh 3403 뒤 쪽 번호 제어만 남은 줄 vpos 3903).
/// 두 형태 모두 개체 줄은 개체 띠 높이를 그대로 적고, 한/글 2020 Print 는 제목을 저장 vpos 에 둔다.
fn control_only_overlapping_shape_frame(first: &Paragraph) -> bool {
    use crate::model::paragraph::LineSeg;
    if !first.text.is_empty()
        || !first.char_offsets.is_empty()
        || first.stored_text_partition_is_dirty()
        || first.cell_format_vpos_dirty
        || first.line_segs.len() < 2
    {
        return false;
    }
    let overlapping = first.line_segs.windows(2).enumerate().all(|(index, _)| {
        super::stored_line_ladder::stored_overlap_advance_hu(
            first,
            index,
            first.line_segs.len(),
            true,
        )
        .is_some()
    });
    let closed = first.line_segs.windows(2).all(|pair| {
        pair[0].tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && pair[1].tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && pair[0].line_height > 0
            && i64::from(pair[0].vertical_pos)
                + i64::from(pair[0].line_height)
                + i64::from(pair[0].line_spacing)
                == i64::from(pair[1].vertical_pos)
    });
    if !overlapping && !closed {
        return false;
    }
    let mut shapes = first
        .controls
        .iter()
        .enumerate()
        .filter_map(|(index, control)| {
            if let Control::Shape(shape) = control {
                shape.common().treat_as_char.then_some((index, shape))
            } else {
                None
            }
        });
    let Some((index, shape)) = shapes.next() else {
        return false;
    };
    if shapes.next().is_some()
        || first.controls.iter().enumerate().any(|(other, control)| {
            other != index
                && (control.is_logical_inline()
                    || matches!(
                        control,
                        Control::Shape(_)
                            | Control::Picture(_)
                            | Control::Table(_)
                            | Control::Form(_)
                            | Control::Equation(_)
                            | Control::AutoNumber(_)
                            | Control::Ruby(_)
                            | Control::Unknown(_)
                    ))
        })
        || first.empty_control_stream_position(index).is_none()
        || super::composer::shape_caption_for_layout(shape).is_some()
    {
        return false;
    }
    let Some(slot) = super::composer::control_slot_line_index(first, index) else {
        return false;
    };
    // 겹침 사다리는 개체가 마지막 줄을 소유한다. 닫힌 사다리는 개체 줄이 어디든 그 줄 높이가 띠다.
    if overlapping && !closed && slot != first.line_segs.len() - 1 {
        return false;
    }
    let Some(owner) = first.line_segs.get(slot) else {
        return false;
    };
    let common = shape.common();
    let frame = i64::from(shape.flow_height_hu())
        + i64::from(common.margin.top)
        + i64::from(common.margin.bottom);
    owner.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && frame > 0
        && i64::from(owner.line_height) == frame
}

/// 글 없는 첫 문단의 한 줄이 글자처럼 취급한 도형과 그 캡션을 합친 상자를 그대로 적었는가.
///
/// 도형 띠가 줄 하나로 닫혀 있으므로, 개체 없는 다음 문단이 두 문단의 간격까지 닫으면 첫 줄의
/// vpos는 쪽 원점에서 잰 앞 간격이다(docs#897 10쪽: 줄 vpos 300 = 앞 간격, 줄 높이 46718 =
/// 묶음 44568 + 캡션 간격 850 + 캡션 줄 1300, 다음 저장 vpos 48858 = 줄 끝 + 간격 500 + 300).
fn captioned_inline_shape_fills_line(first: &Paragraph, next: &Paragraph, dpi: f64) -> bool {
    let ([line], [Control::Shape(shape)]) = (first.line_segs.as_slice(), first.controls.as_slice())
    else {
        return false;
    };
    let common = shape.common();
    let caption = super::composer::shape_caption_for_layout(shape);
    if caption.is_none()
        || !common.treat_as_char
        || !first.text.is_empty()
        || !next.controls.is_empty()
        || first.stored_text_partition_is_dirty()
        || first.cell_format_vpos_dirty
        || next.stored_text_partition_is_dirty()
        || next.cell_format_vpos_dirty
    {
        return false;
    }
    let frame = super::composer::captioned_shape_height_px(
        hwpunit_to_px(shape.flow_height_hu(), dpi),
        &caption,
        dpi,
    ) + hwpunit_to_px(
        i32::from(common.margin.top) + i32::from(common.margin.bottom),
        dpi,
    );
    (frame - hwpunit_to_px(line.line_height, dpi)).abs() <= hwpunit_to_px(1, dpi)
}

/// 다음 문단이 없는 구역 끝 문단의 쪽 첫 저장 줄 판정. 합성 줄·더러운 저장 줄·문단 기준
/// 그림이나 글자처럼 취급 도형이 줄 원점을 함께 소유하는 문단은 제외한다.
fn section_last_margin_is_page_relative(
    first: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> bool {
    let (Some(first_seg), Some(last_seg)) = (first.line_segs.first(), first.line_segs.last())
    else {
        return false;
    };
    let first_before = styles
        .para_styles
        .get(first.para_shape_id as usize)
        .map_or(0.0, |style| style.spacing_before);
    first_before > 0.5
        && first_seg.vertical_pos > 0
        && (hwpunit_to_px(first_seg.vertical_pos, dpi) - first_before).abs() <= 0.5
        && first_seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && last_seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && !first.stored_text_partition_is_dirty()
        && !first.cell_format_vpos_dirty
        && !has_paragraph_float_graphic(first)
        && !first
            .controls
            .iter()
            .any(|control| matches!(control, Control::Shape(shape) if shape.common().treat_as_char))
}

/// 문단의 첫 저장 줄이 글자처럼 놓인 표 하나의 바깥 상자(위 여백 + 표 + 아래 여백)와 같은가.
/// 그 표는 자기 줄 위끝에서 시작하므로 앞 문단의 도형과 원점을 나누지 않는다. 명시적 쪽 나눔으로
/// 쪽을 연 글머리 도형 제목 뒤에서도 저장 간격이 닫히면 쪽 원점은 0 이다(문서 이슈 #538 8쪽:
/// 줄 vpos 500 = 앞 간격, 500 + 1599 + 1200 = 표 줄 vpos 3299, 표 줄 36898 = 283 + 36332 + 283,
/// 한/글 2020 Print 표 위 괘선 180.0px = 본문 위끝 + 3299HU + 위 여백 283HU).
fn first_line_is_inline_table_box(para: &Paragraph) -> bool {
    let (Some(line), [Control::Table(table)]) = (para.line_segs.first(), para.controls.as_slice())
    else {
        return false;
    };
    table.common.treat_as_char
        && table.caption.is_none()
        && i64::from(line.line_height)
            == i64::from(table.common.height)
                + i64::from(table.outer_margin_top)
                + i64::from(table.outer_margin_bottom)
}

/// 한 문단의 저장 줄이 앞 줄 끝에서 이어지는가.
fn stored_lines_are_contiguous(lines: &[crate::model::paragraph::LineSeg]) -> bool {
    !lines.is_empty()
        && lines.windows(2).all(|pair| {
            i64::from(pair[0].vertical_pos)
                + i64::from(pair[0].line_height)
                + i64::from(pair[0].line_spacing)
                == i64::from(pair[1].vertical_pos)
        })
}

/// 문단의 유일한 개체가 글자처럼 취급한 도형이고 바깥 여백까지 자기 저장 줄 높이에 드는가.
/// 이런 도형은 별도 세로 밴드를 만들지 않으므로 줄 원점을 함께 소유하지 않는다.
fn inline_shape_fits_owner_line(para: &Paragraph) -> bool {
    let [Control::Shape(shape)] = para.controls.as_slice() else {
        return false;
    };
    let common = shape.common();
    let frame = i64::from(shape.flow_height_hu())
        + i64::from(common.margin.top)
        + i64::from(common.margin.bottom);
    // 여러 줄 문단은 도형을 품은 그 줄의 높이와 비교한다(문서 이슈 #286 2쪽: 넉 줄 문단의
    // 첫 줄 1600 안에 글머리 묶음 1412).
    let owner = super::layout::control_line_seg_index(para, 0).unwrap_or(0);
    common.treat_as_char
        && !common.affect_line_spacing
        && common.vertical_offset == 0
        && super::composer::shape_caption_for_layout(shape).is_none()
        && para
            .line_segs
            .get(owner)
            .is_some_and(|line| frame > 0 && frame <= i64::from(line.line_height))
}

/// 쪽 첫 저장 줄의 vpos가 문단 앞 간격을 포함하면 쪽 원점은 0이다.
/// 다음 문단의 저장 사다리도 앞 간격을 계상하는지 확인하여 측정과 배치가
/// 같은 원점을 소비한다. 명시적 쪽 나눔도 원본 앞 간격과 다음 줄이 같은
/// 사다리를 닫으면 이 원점을 소유한다. 합성 줄은 이 증거로 사용하지 않는다.
pub(crate) fn stored_first_margin_is_page_relative(
    first: &Paragraph,
    next: Option<&Paragraph>,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> bool {
    let Some(first_seg) = first.line_segs.first() else {
        return false;
    };
    let Some(last_seg) = first.line_segs.last() else {
        return false;
    };
    let Some(next) = next else {
        // 구역의 마지막 문단은 닫을 다음 저장 사다리가 없다. 다음 구역은 새 쪽에서 시작하므로
        // 첫 저장 줄 vpos 가 자기 앞 간격과 같다는 사실만이 쪽 원점 0 의 증거다
        // (#9833 0254 5쪽: 구역 0 끝 TAC 표 문단 vpos 1500 = 앞 간격, 한/글 2020 Print 표
        // 위끝도 본문 위끝 + 20px).
        return section_last_margin_is_page_relative(first, styles, dpi);
    };
    let Some(next_seg) = next.line_segs.first() else {
        return false;
    };
    let first_before = styles
        .para_styles
        .get(first.para_shape_id as usize)
        .map(|style| style.spacing_before)
        .unwrap_or(0.0);
    let next_before = styles
        .para_styles
        .get(next.para_shape_id as usize)
        .map(|style| style.spacing_before)
        .unwrap_or(0.0);
    let first_after = styles
        .para_styles
        .get(first.para_shape_id as usize)
        .map(|style| style.spacing_after)
        .unwrap_or(0.0);
    // A paragraph-relative float can reserve the intervening band instead
    // of ordinary text advances. Its complete outer frame independently
    // closes the next saved line, so the first margin is still page-relative.
    let float_closes_next = matches!(first.controls.as_slice(), [Control::Table(table)]
        if paragraph_float_frame_end_hu(first) == Some(i64::from(next_seg.vertical_pos))
            && i64::from(last_seg.vertical_pos) + i64::from(last_seg.line_height)
                <= i64::from(table.common.vertical_offset) + i64::from(table.outer_margin_top))
        && !first.stored_text_partition_is_dirty()
        && !next.stored_text_partition_is_dirty()
        && !first.cell_format_vpos_dirty
        && !next.cell_format_vpos_dirty
        && next.controls.is_empty();
    // 빈 host 의 저장 줄이 앞 간격 뒤에 있고 표 바깥 상자가 문단 윗변(원점 0)에서 다음 저장 줄을
    // 닫아도 같은 증거다. 앵커 줄은 표에 흡수돼 표보다 위에 있을 필요가 없다(03791 3쪽 pi=24:
    // 줄 vpos 500 = 앞 간격, 566 + 12294 + 566 = 다음 저장 vpos 13426, 한/글 2020 Print 위 괘선
    // 116.0px = 본문 위끝 + 566HU).
    let first_before_hu = i64::from(crate::renderer::px_to_hwpunit(first_before, dpi));
    let anchor_box_closes_next = first.text.is_empty()
        && next.controls.is_empty()
        && !first.stored_text_partition_is_dirty()
        && !next.stored_text_partition_is_dirty()
        && !first.cell_format_vpos_dirty
        && !next.cell_format_vpos_dirty
        && matches!(first.controls.as_slice(), [Control::Table(table)]
        if crate::renderer::stored_float_anchor::stored_box_below_paragraph_top_hu(
            first, Some(next), table, first_before_hu,
        )
        .is_some()
            && super::float_placement::is_para_topbottom_float(&table.common)
            || super::float_placement::stored_empty_host_frame::stored_outer_box_owns_negative_offset(
                first, next, table, first_seg.vertical_pos, next_seg.vertical_pos,
                first_before_hu,
            ));
    // [#8997] 빈 host 줄을 흡수한 문단 기준 그림의 바깥 상자도 다음 저장 줄을 닫으면 같은
    // 증거다. 첫 줄 vpos 는 앞 간격(쪽 원점 0 + 앞 간격)이고, 상자는 문단 시작(원점 0)에서
    // 오프셋·위 여백 뒤에 놓인다(1543000-202100035 s2 pi952: 줄 vpos 500 = 앞 간격, 다음
    // 저장 vpos 20984 = 위 여백 283 + 캡션 그림 + 아래 여백 283, 한컴 Print 의 캡션 위끝도
    // 본문 위끝 + 위 여백).
    let picture_closes_next = absorbed_picture_frame_end_px(first, dpi).is_some_and(|end| {
        (end - hwpunit_to_px(next_seg.vertical_pos, dpi)).abs() <= 0.5
            && !next.stored_text_partition_is_dirty()
            && !next.cell_format_vpos_dirty
            && next.controls.is_empty()
    });
    // 그림이 host 줄 아래(세로 오프셋 ≥ 줄 끝)에 놓여도 문단 시작(원점 0)에서 잰 바깥 상자가
    // 다음 저장 줄을 닫으면 같은 증거다. 표의 `float_closes_next` 와 같은 등식이다
    // (한국역량체계 연구 36쪽 pi=109: 줄 vpos 700 = 앞 간격, 줄 끝 1800 ≤ 오프셋 2017,
    // 2017 + 그림 29580 = 다음 저장 vpos 31597).
    let picture_below_line_closes_next = match first.controls.as_slice() {
        [Control::Picture(picture)] => {
            let common = &picture.common;
            let offset = i64::from(crate::renderer::float_placement::signed_hwpunit(
                common.vertical_offset,
            ));
            !common.treat_as_char
                && common.text_wrap == crate::model::shape::TextWrap::TopAndBottom
                && common.vert_rel_to == crate::model::shape::VertRelTo::Para
                && common.vert_align == crate::model::shape::VertAlign::Top
                && picture.caption.is_none()
                && offset >= 0
                && i64::from(last_seg.vertical_pos) + i64::from(last_seg.line_height)
                    <= offset + i64::from(common.margin.top)
                && offset
                    + i64::from(common.margin.top)
                    + i64::from(common.height)
                    + i64::from(common.margin.bottom)
                    == i64::from(next_seg.vertical_pos)
                && !first.stored_text_partition_is_dirty()
                && !next.stored_text_partition_is_dirty()
                && !first.cell_format_vpos_dirty
                && !next.cell_format_vpos_dirty
                && next.controls.is_empty()
        }
        _ => false,
    };
    let picture_closes_next = picture_closes_next || picture_below_line_closes_next;
    // 손상 입력의 저장 줄 값은 i32 뺄셈을 넘칠 수 있어 위 등식처럼 i64 로 잰다.
    let stored_gap_hu = i64::from(next_seg.vertical_pos)
        - i64::from(last_seg.vertical_pos)
        - i64::from(last_seg.line_height)
        - i64::from(last_seg.line_spacing);
    let stored_gap = stored_gap_hu as f64 * dpi / crate::renderer::HWPUNIT_PER_INCH;
    // 명시적 나눔만으로 저장 축을 정하지 않는다. 첫 줄의 앞 간격과
    // 두 문단 사이의 아래·위 간격이 함께 닫혀야 새 쪽의 절대 원점이다.
    // 아래 간격이 0이어도 완전한 저장 단계다. 명시적 쪽 나눔의 첫
    // 앞 간격을 원점으로 빼면 제목만 맞고 이후 본문이 그만큼 위로 당겨진다.
    // 다음 문단의 앞 간격이 0이어도 같은 저장 경계 등식이 유효하다.
    // 양수 간격을 필수로 요구하면 제목이 보존한 첫 여백만 뒤 본문에서 빠진다.
    let complete_margin_step = (stored_gap - first_after - next_before).abs() <= 0.5;
    let next_margin_step = first.column_type != crate::model::paragraph::ColumnBreakType::Page
        && (stored_gap - next_before).abs() <= 0.5;
    // [#9060] 첫 문단이 쪽을 다 채워 다음 문단이 새 쪽에서 다시 시작하면 같은 쪽 안의
    // 간격 단계로 닫을 수 없다. 그 다음 문단도 새 쪽 첫머리에서 자기 앞 간격과 같은
    // 저장 위끝을 가지면, 두 쪽이 같은 「쪽 위끝 + 앞 간격」 인코딩임을 서로 입증한다
    // (한/글 2020 Print·저장 vpos: ODA 보고서 79쪽 <표 3-23> 줄 vpos 420 = 앞 간격, 쪽을
    // 채운 뒤 다음 문단 vpos 300 = 그 문단의 앞 간격, 한컴 표 위 괘선이 본문 위끝 + 5.6px).
    // 새 쪽 첫머리에서 저장 위끝 0 으로 다시 시작해도(한/글이 그 문단의 앞 간격을 쪽 위에서
    // 버린 경우) 같은 쪽마다 원점 0 인 인코딩의 증거다(용역설계서 14쪽: 쪽을 채운 표 문단
    // vpos 568 = 앞 간격, 다음 표 문단은 새 쪽 vpos 0, 한컴 Print 표 위 괘선은 본문 위끝 + 앞 간격
    // + 바깥 위 여백).
    let next_restarts_at_own_margin = i64::from(next_seg.vertical_pos)
        < i64::from(last_seg.vertical_pos) + i64::from(last_seg.line_height)
        && (next_seg.vertical_pos == 0
            || (next_before > 0.5
                && (hwpunit_to_px(next_seg.vertical_pos, dpi) - next_before).abs() <= 0.5))
        && !first.stored_text_partition_is_dirty()
        && !next.stored_text_partition_is_dirty()
        && !first.cell_format_vpos_dirty
        && !next.cell_format_vpos_dirty;
    // 글자처럼 취급되는 도형이 있는 첫 문단은 제목과 개체가 저장 원점을 함께
    // 소유한다. 문단 앞 여백만으로 쪽 원점을 다시 정하면 후속 표가 그 여백만큼
    // 위로 이동한다. 일반 텍스트 문단의 여백 사다리와 구분한다(#6797 7쪽).
    let overlapping_inline_frame = control_only_overlapping_shape_frame(first)
        && !next.stored_text_partition_is_dirty()
        && !next.cell_format_vpos_dirty;
    // 명시적으로 새 쪽을 여는 본문 제목의 끝 도형이 저장 글줄 안에 들어가면
    // 도형을 위한 별도 세로 밴드는 없다. 다음 문단이 저장 간격을 완전히 닫을 때
    // 첫 줄 앞 여백은 쪽 원점부터의 거리다.
    // [#10537] 자연 쪽 경계의 제목도 같다. 줄 안에 드는 글머리 도형(❑ 묶음, 높이 = 줄 높이)
    // 뒤를 개체 없는 글 문단이 같은 저장 간격으로 닫으면 별도 밴드도 후속 개체 축도 없다
    // (식약처 제안요청서 9쪽 pi=113: 줄 vpos 2000 = 앞 간격, 2000 + 1575 + 1200 + 다음 앞 간격
    // 1200 = 다음 저장 vpos 5975, 한/글 2020 Print 제목 글자 위끝 91.41pt = 본문 위끝 70.87pt
    // + 앞 간격 20pt). 다음 문단이 개체를 가지면 그 개체가 원점을 함께 소유하므로(#6797 7쪽)
    // 명시적 쪽 나눔의 끝 도형만 받는다. 다음 문단의 개체도 자기 저장 줄 안에 드는 글머리 도형이면
    // 후속 개체 축이 아니다(문서 이슈 #268 20쪽: 글머리 타원 1304 를 1600 줄에 둔 문단이 이어지고,
    // 줄 vpos 1000 = 앞 간격, 다음 저장 vpos 14800 = 13800 + 앞 간격 1000).
    let inline_title_fits_line = match (first.line_segs.as_slice(), first.controls.as_slice()) {
        (lines, [Control::Shape(_)])
            if ((lines.len() == 1
                && first.column_type == crate::model::paragraph::ColumnBreakType::Page
                && first.control_text_positions().first()
                    == Some(&first.text.chars().count()))
                || next.controls.is_empty()
                || inline_shape_fits_owner_line(next)
                || (first.column_type == crate::model::paragraph::ColumnBreakType::Page
                    && first_line_is_inline_table_box(next)))
                && stored_lines_are_contiguous(lines)
                && !first.stored_text_partition_is_dirty()
                && !first.cell_format_vpos_dirty
                && !next.stored_text_partition_is_dirty()
                && !next.cell_format_vpos_dirty
                && complete_margin_step
                && !first.text.trim().is_empty() =>
        {
            inline_shape_fits_owner_line(first)
        }
        _ => false,
    };
    let first_vpos_px = hwpunit_to_px(first_seg.vertical_pos, dpi);
    let first_margin_matches = (first_vpos_px - first_before).abs() <= 0.5
        || (overlapping_inline_frame && first_vpos_px > 0.0 && first_vpos_px <= first_before);
    (overlapping_inline_frame
        || inline_title_fits_line
        || (complete_margin_step && captioned_inline_shape_fills_line(first, next, dpi))
        || !first.controls.iter().any(
            |control| matches!(control, Control::Shape(shape) if shape.common().treat_as_char),
        ))
        && (picture_closes_next || !has_paragraph_float_graphic(first))
        && !has_paragraph_float_graphic(next)
        && first_seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && last_seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && next_seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && next_before >= 0.0
        && first_before > 0.5
        && first_margin_matches
        && (float_closes_next
            || anchor_box_closes_next
            || picture_closes_next
            || complete_margin_step
            || next_margin_step
            || next_restarts_at_own_margin)
}

/// 완전한 인라인 표의 저장 상자 뒤에서 새 본문 사다리가 0으로 재시작하면
/// 다음 문단이 새 쪽을 소유한다. 표 완료 뒤 좌표 축을 닫는 것과 쪽 경계
/// 보존은 별개다. 단순 vpos 되감김이나 표 크기만으로 판정하지 않는다.
pub(crate) fn stored_inline_frame_restarts_page(
    previous: &Paragraph,
    current: &Paragraph,
    next: Option<&Paragraph>,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> bool {
    use crate::model::paragraph::LineSeg;
    let [Control::Table(table)] = previous.controls.as_slice() else {
        return false;
    };
    let [object_line] = previous.line_segs.as_slice() else {
        return false;
    };
    let [first] = current.line_segs.as_slice() else {
        return false;
    };
    let Some(next) = next else {
        return false;
    };
    let Some(successor) = next.line_segs.first() else {
        return false;
    };
    if !table.common.treat_as_char
        || table.common.height == 0
        || object_line.vertical_pos <= 0
        || object_line.line_height <= 0
        || object_line.line_spacing < 0
        || i64::from(object_line.line_height)
            != i64::from(table.common.height)
                + i64::from(table.outer_margin_top)
                + i64::from(table.outer_margin_bottom)
        || previous
            .text
            .chars()
            .any(|ch| !ch.is_whitespace() && !ch.is_control() && ch != '\u{FFFC}')
        || first.vertical_pos != 0
        || first.line_height <= 0
        || first.line_spacing < 0
        || [previous, current, next]
            .iter()
            .any(|p| p.stored_text_partition_is_dirty() || p.cell_format_vpos_dirty)
        || [object_line, first, successor].iter().any(|seg| {
            seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || seg.tag & LineSeg::TAG_FIRST_SEGMENT == 0
        })
        || object_line.segment_width <= 0
        || successor.segment_width <= 0
    {
        return false;
    }
    let line_advance = i64::from(first.line_height) + i64::from(first.line_spacing);
    let current_advance = match current.controls.as_slice() {
        [] if !current.text.trim().is_empty() && first.segment_width > 0 => line_advance,
        [Control::Table(table)]
            if current
                .text
                .chars()
                .all(|ch| ch.is_whitespace() || ch.is_control() || ch == '\u{fffc}') =>
        {
            if table.common.treat_as_char {
                let frame = i64::from(table.common.height)
                    + i64::from(table.outer_margin_top)
                    + i64::from(table.outer_margin_bottom);
                if first.segment_width <= 0 || i64::from(first.line_height) != frame {
                    return false;
                }
                line_advance
            } else if let Some(frame) =
                paragraph_float_frame_end_hu(current).filter(|_| table.common.width > 0)
            {
                // 폭 없는 앵커 줄도 표의 완전한 프레임을 점유한다. 작은
                // placeholder 줄 높이만으로 뒤 저장 사다리를 판정하지 않는다.
                line_advance.max(frame)
            } else {
                return false;
            }
        }
        _ => return false,
    };
    let Some(current_style) = styles.para_styles.get(current.para_shape_id as usize) else {
        return false;
    };
    let Some(next_style) = styles.para_styles.get(next.para_shape_id as usize) else {
        return false;
    };
    let spacing = current_style.spacing_after + next_style.spacing_before;
    if !spacing.is_finite() || spacing < 0.0 || !dpi.is_finite() || dpi <= 0.0 {
        return false;
    }
    let expected = current_advance + (spacing * 7200.0 / dpi).round() as i64;
    // 새로운 제목과 그 다음 줄은 같은 원본 사다리를 닫는다. 문단마다
    // 0을 쓰는 로컬 좌표와 편집 후 재조판에는 이 독립 증거가 없다.
    i64::from(successor.vertical_pos) == expected
}
