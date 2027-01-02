//! 다음 물리 쪽의 자리차지 그림 소유 후보를 조회한다.
//! 저장 줄·각주 예약·그림/캡션 요구 높이를 조회하며 큐와 페이지 상태는 변경하지 않는다.
//! 가용 높이는 기존 두 분기의 지연 호출로 읽는다. 페이지 전이와 발행은 R5 소유다.

use super::super::{is_synthetic_line_seg, para_has_visible_text};
use crate::model::{
    control::Control, paragraph::Paragraph, provenance::LayoutCompatibilityProfile,
    shape::CaptionDirection,
};
use crate::renderer::{hwpunit_to_px, pagination::PageItem, style_resolver::ResolvedStyleSet};

pub(in crate::renderer::typeset) struct DeferredPicturePage<'a> {
    pub profile: LayoutCompatibilityProfile,
    pub col_count: u16,
    pub current_items: &'a [PageItem],
    pub current_footnote_height: f64,
    pub current_height: f64,
}

/// 저장 후보만 반환한다. 앵커 본문 배치와 그림 큐 반영은 호출자에 남긴다.
#[allow(clippy::too_many_arguments)]
pub(in crate::renderer::typeset) fn next_page_owner(
    page: DeferredPicturePage<'_>,
    available_height: impl Fn() -> f64,
    dpi: f64,
    para_idx: usize,
    para: &Paragraph,
    paragraphs: &[Paragraph],
    ctrl: &Control,
    styles: &ResolvedStyleSet,
) -> Option<(Vec<usize>, crate::renderer::pagination::WrapAnchorRef)> {
    use crate::model::shape::{HorzAlign, HorzRelTo, TextWrap, VertAlign, VertRelTo};

    let Control::Picture(picture) = ctrl else {
        return None;
    };
    if let Some(owner) =
        left_picture_owner(&page, &available_height, dpi, para_idx, paragraphs, picture)
    {
        return Some(owner);
    }
    let common = &picture.common;
    let has_bottom_caption = picture
        .caption
        .as_ref()
        .is_some_and(|caption| matches!(caption.direction, CaptionDirection::Bottom));
    if !(page.profile.hwp5_stored_pagination_layout() || page.profile.hwpx_stored_layout())
        || page.profile.session_edited()
        || para.stored_text_partition_is_dirty()
        || page.col_count != 1
        || page.current_items.is_empty()
        || page.current_footnote_height <= 0.0
        || !para_has_visible_text(para)
        || common.treat_as_char
        || !common.flow_with_text
        || common.allow_overlap
        || !matches!(common.text_wrap, TextWrap::Square)
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || !matches!(common.vert_align, VertAlign::Top)
        || !matches!(common.horz_rel_to, HorzRelTo::Column)
        || !matches!(common.horz_align, HorzAlign::Left)
        || common.horizontal_offset == 0
        || !has_bottom_caption
    {
        return None;
    }

    // 다음 문단의 vpos=0 좁은 띠는 한컴 저장 흐름에서 그림의 다음 물리 쪽 소유를
    // 직접 가리킨다. 같은 문단의 전폭 줄 뒤에서 재개하는 경우와 다음 문단이
    // 좁은 띠로 시작하는 경우를 모두 수용하되, 이 저장 형상이 없는 일반
    // 자리차지 그림을 옮기지 않는다.
    let next_para = paragraphs.get(para_idx + 1)?;
    if next_para.stored_text_partition_is_dirty() {
        return None;
    }
    let (reset_idx, reset_seg) = next_para.line_segs.iter().enumerate().find(|(_, seg)| {
        !is_synthetic_line_seg(seg)
            && seg.vertical_pos == 0
            && seg.column_start == 0
            && seg.segment_width > 0
            && (seg.segment_width as i32 - common.horizontal_offset as i32).abs() <= 200
    })?;
    let has_full_width_before_reset = reset_idx > 0
        && next_para.line_segs[..reset_idx]
            .iter()
            .any(|seg| seg.segment_width > reset_seg.segment_width.saturating_add(1000));
    // 다음 문단이 좁은 띠로 시작하면 그 문단 전체의 저장 진행 높이가 현재 각주
    // 예약 뒤의 가용 높이를 초과해야만 다음 물리 쪽 소유로 확정한다. 이 조건이
    // 없으면 단순히 그림 옆을 흐르는 문단을 이후의 무관한 쪽 나눔에 묶을 수 있다.
    let next_para_starts_on_next_page = reset_idx == 0 && {
        let stored_flow_height = next_para
            .line_segs
            .iter()
            .enumerate()
            .map(|(idx, seg)| {
                let trailing_spacing = if idx + 1 < next_para.line_segs.len() {
                    seg.line_spacing
                } else {
                    0
                };
                hwpunit_to_px(seg.line_height + trailing_spacing, dpi)
            })
            .sum::<f64>();
        page.current_height + stored_flow_height > available_height() + 0.5
    };
    if !has_full_width_before_reset && !next_para_starts_on_next_page {
        return None;
    }

    // `vertical_offset + height`는 그림 자체가 차지하는 저장 vpos 구간의 끝이다.
    // 같은 cs/sw인 문단이라도 이 범위를 넘어가면 다음 일반 본문까지 어울림이
    // 새어 나간다. 반대로 빈 안내 문단은 글자가 없어도 뒤의 보이는 문단에
    // 어울림 계약을 전달하므로 포함한다. #3821의156쪽은 문단1693–1697이
    // 이 띠에 속하고 문단1698은 바로 뒤에서 제외되는 실물 사례다.
    let image_wrap_bottom_vpos = common
        .vertical_offset
        .saturating_add(common.height)
        .min(i32::MAX as u32) as i32;
    let wrap_target_para_indices = square_picture_wrap_band_target_paragraphs(
        paragraphs,
        para_idx + 1,
        reset_seg.vertical_pos,
        image_wrap_bottom_vpos,
        reset_seg.column_start,
        reset_seg.segment_width,
    );
    if wrap_target_para_indices.is_empty() {
        return None;
    }

    // 자리차지 그림은 배치 커서를 전진시키지 않지만 이 저장 계약에서는 그림과
    // 캡션을 담을 물리 공간이 필요하다. 기존 각주를 제외한 현재 쪽 말미에
    // 그림 프레임조차 들어가지 않으면 현재 PageItem을 만들지 않고 다음 쪽
    // 대기열로 보낸다.
    let image_frame_height = hwpunit_to_px(
        common.height as i32 + common.margin.top as i32 + common.margin.bottom as i32,
        dpi,
    );
    let caption_height = crate::renderer::layout::LayoutEngine::new(dpi)
        .calculate_caption_height(&picture.caption, styles);
    let caption_spacing = picture
        .caption
        .as_ref()
        .map(|caption| hwpunit_to_px(caption.spacing as i32, dpi))
        .unwrap_or(0.0);
    let frame_height = image_frame_height + caption_height + caption_spacing;
    (page.current_height + frame_height > available_height() + 0.5).then_some((
        wrap_target_para_indices,
        crate::renderer::pagination::WrapAnchorRef {
            anchor_para_index: para_idx,
            anchor_cs: reset_seg.column_start,
            anchor_sw: reset_seg.segment_width as i32,
            band_y_range: None,
            host_line_start: None,
        },
    ))
}

/// 단 왼쪽 어울림 그림이 호스트를 앞 쪽에 두고 다음 쪽 맨 위로 넘어간 저장 형상을 찾는다.
///
/// 그림이 호스트 옆에 있으면 호스트의 줄이 그림 폭만큼 좁아진다. 호스트의 저장 줄이 모두
/// 그림 자리에서 시작하고, 쪽을 새로 연 다음 본문 문단의 첫 줄(`vpos=0`)이 정확히
/// `그림 폭 + 좌우 바깥 여백` 만큼 들어가며 줄 끝은 호스트와 같으면, 그 띠를 만든 개체는
/// 이 그림뿐이다. 사이에는 개체 없는 빈 문단만 허용한다.
fn left_picture_owner(
    page: &DeferredPicturePage<'_>,
    available_height: &impl Fn() -> f64,
    dpi: f64,
    para_idx: usize,
    paragraphs: &[Paragraph],
    picture: &crate::model::image::Picture,
) -> Option<(Vec<usize>, crate::renderer::pagination::WrapAnchorRef)> {
    use crate::model::paragraph::ColumnBreakType;
    use crate::model::shape::{HorzAlign, HorzRelTo, TextWrap, VertAlign, VertRelTo};

    let common = &picture.common;
    let para = paragraphs.get(para_idx)?;
    if !(page.profile.hwp5_stored_pagination_layout() || page.profile.hwpx_stored_layout())
        || page.profile.session_edited()
        || page.col_count != 1
        || page.current_items.is_empty()
        || !para_has_visible_text(para)
        || picture.caption.is_some()
        || common.treat_as_char
        || !common.flow_with_text
        || common.allow_overlap
        || common.text_wrap != TextWrap::Square
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || common.vertical_offset != 0
        || common.horz_rel_to != HorzRelTo::Column
        || common.horz_align != HorzAlign::Left
        || common.horizontal_offset != 0
    {
        return None;
    }
    let stored = |para: &Paragraph| {
        !para.stored_text_partition_is_dirty()
            && !para.line_segs.is_empty()
            && !para.line_segs.iter().any(is_synthetic_line_seg)
    };
    let (width, height) = crate::renderer::layout::picture_flow_frame_size_hu(picture);
    let frame_width = width
        .checked_add(i32::from(common.margin.left))?
        .checked_add(i32::from(common.margin.right))?;
    let frame_height = height
        .checked_add(i32::from(common.margin.top))?
        .checked_add(i32::from(common.margin.bottom))?;
    let host = para.line_segs.first()?;
    let line_end = host.column_start.checked_add(host.segment_width)?;
    if !stored(para)
        || width <= 0
        || height <= 0
        || host.column_start >= frame_width
        || para.line_segs.iter().any(|line| {
            line.column_start != host.column_start || line.segment_width != host.segment_width
        })
    {
        return None;
    }

    let mut previous = para.line_segs.last()?.vertical_pos;
    let mut opening = None;
    for (index, next) in paragraphs.iter().enumerate().skip(para_idx + 1) {
        if !stored(next) || next.column_type != ColumnBreakType::None {
            return None;
        }
        if next.line_segs[0].vertical_pos < previous {
            opening = Some((index, next));
            break;
        }
        if para_has_visible_text(next) || !next.controls.is_empty() {
            return None;
        }
        previous = next.line_segs.last()?.vertical_pos;
    }
    let (opening_idx, opening) = opening?;
    let band = &opening.line_segs[0];
    if band.vertical_pos != 0
        || band.column_start != frame_width
        || band.column_start.checked_add(band.segment_width)? != line_end
        || !para_has_visible_text(opening)
    {
        return None;
    }
    // 새 쪽 첫 줄 옆에 자기 그림을 둔 문단은 앞 그림의 이월을 증명하지 못한다.
    let own_frame_opens_band = opening.controls.iter().any(|control| {
        let common = match control {
            Control::Picture(picture) => &picture.common,
            Control::Shape(shape) => shape.common(),
            Control::Table(table) => &table.common,
            _ => return false,
        };
        !common.treat_as_char
            && common.text_wrap == TextWrap::Square
            && crate::renderer::float_placement::signed_hwpunit(common.vertical_offset)
                < band.line_height
    });
    if own_frame_opens_band
        || page.current_height + hwpunit_to_px(frame_height, dpi) <= available_height() + 0.5
    {
        return None;
    }
    let targets = square_picture_wrap_band_target_paragraphs(
        paragraphs,
        opening_idx,
        0,
        frame_height,
        band.column_start,
        band.segment_width,
    );
    (!targets.is_empty()).then_some((
        targets,
        crate::renderer::pagination::WrapAnchorRef {
            anchor_para_index: para_idx,
            anchor_cs: band.column_start,
            anchor_sw: band.segment_width,
            band_y_range: None,
            host_line_start: Some(host.column_start),
        },
    ))
}

/// 본문 아래 끝을 넘어 다음 쪽 맨 위로 간 왼쪽 어울림 그림 옆에 저장된 글 띠를 찾는다.
///
/// 새 쪽 첫 저장 줄(`vpos=0`)이 정확히 `가로 오프셋 + 좌우 바깥 여백 + 그림 폭`에서 시작하면
/// 그 띠를 만든 개체는 이월한 그림이다. 첫 줄은 앞 쪽에서 시작한 문단의 가운데 줄일 수 있다
/// (문서 #710: 116쪽 끝 그림 635 + 17678 + 1417 = 117쪽 첫 줄 19730, 113쪽 첫 줄은 문단 둘째 줄).
pub(in crate::renderer::typeset) fn stored_overflow_picture_band(
    para_idx: usize,
    paragraphs: &[Paragraph],
    ctrl: &Control,
    dpi: f64,
) -> Option<(Vec<usize>, crate::renderer::pagination::WrapAnchorRef)> {
    use crate::model::paragraph::ColumnBreakType;
    use crate::model::shape::{HorzAlign, HorzRelTo, TextWrap};

    let Control::Picture(picture) = ctrl else {
        return None;
    };
    let common = &picture.common;
    let left = crate::renderer::float_placement::signed_hwpunit(common.horizontal_offset);
    if common.text_wrap != TextWrap::Square
        || common.horz_rel_to != HorzRelTo::Column
        || common.horz_align != HorzAlign::Left
        || left < 0
    {
        return None;
    }
    let (width, height) = crate::renderer::layout::picture_flow_frame_size_hu(picture);
    let band_start = left
        .checked_add(width)?
        .checked_add(i32::from(common.margin.left))?
        .checked_add(i32::from(common.margin.right))?;
    let caption = i32::try_from(crate::renderer::layout::picture_vertical_caption_hu(
        picture, dpi,
    ))
    .ok()?;
    let band_end = height
        .checked_add(caption)?
        .checked_add(i32::from(common.margin.top))?
        .checked_add(i32::from(common.margin.bottom))?;

    let mut previous = paragraphs.get(para_idx)?.line_segs.last()?.vertical_pos;
    for (index, next) in paragraphs.iter().enumerate().skip(para_idx + 1) {
        if next.stored_text_partition_is_dirty()
            || next.column_type != ColumnBreakType::None
            || next.line_segs.is_empty()
            || next.line_segs.iter().any(is_synthetic_line_seg)
        {
            return None;
        }
        for line in &next.line_segs {
            if line.vertical_pos >= previous {
                previous = line.vertical_pos;
                continue;
            }
            if line.vertical_pos != 0 || line.column_start != band_start {
                return None;
            }
            let targets = square_picture_wrap_band_target_paragraphs(
                paragraphs,
                index,
                0,
                band_end,
                line.column_start,
                line.segment_width,
            );
            return (!targets.is_empty()).then_some((
                targets,
                crate::renderer::pagination::WrapAnchorRef {
                    anchor_para_index: para_idx,
                    anchor_cs: line.column_start,
                    anchor_sw: line.segment_width,
                    band_y_range: None,
                    host_line_start: None,
                },
            ));
        }
    }
    None
}

/// 오른쪽 어울림 그림이 기준 문단의 쪽이 아니라 다음 쪽 맨 위에 놓였음을 저장 줄로 확인한다.
///
/// 그림이 기준 문단의 쪽에 있으면 그 높이에 걸친 줄은 그림 왼쪽에서 끝난다. 그 쪽의 줄이 모두
/// 그림 자리를 가로지르고, 되감긴 다음 쪽 첫 줄(`vpos 0`)이 정확히 그림의 왼쪽 끝에서 끝나면
/// 그림은 다음 쪽 맨 위에 있다. 문서 #608 7쪽(한/글 2020 Print): 가로 오프셋 32760 인 그림의
/// 기준 줄 36969 부터 7쪽 끝까지 폭 47056, 8쪽 첫 줄부터 30000 까지 폭 32760, 그림 높이 30901.
pub(in crate::renderer::typeset) fn stored_right_picture_next_page(
    para_idx: usize,
    paragraphs: &[Paragraph],
    ctrl: &Control,
    dpi: f64,
) -> Option<(
    crate::renderer::float_placement::ParagraphFloatPlacement,
    (Vec<usize>, crate::renderer::pagination::WrapAnchorRef),
)> {
    use crate::model::paragraph::ColumnBreakType;
    use crate::model::shape::{HorzAlign, HorzRelTo, TextWrap, VertAlign, VertRelTo};
    use crate::renderer::float_placement::{
        signed_hwpunit, ParagraphFloatFlow, ParagraphFloatPlacement,
    };

    let Control::Picture(picture) = ctrl else {
        return None;
    };
    let common = &picture.common;
    let left =
        signed_hwpunit(common.horizontal_offset).checked_sub(i32::from(common.margin.left))?;
    let offset = signed_hwpunit(common.vertical_offset);
    if common.treat_as_char
        || common.text_wrap != TextWrap::Square
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || common.horz_rel_to != HorzRelTo::Column
        || common.horz_align != HorzAlign::Left
        || picture.caption.is_some()
        || left <= 0
    {
        return None;
    }
    let host = paragraphs.get(para_idx)?;
    let (width, height) = crate::renderer::layout::picture_flow_frame_size_hu(picture);
    let height = height
        .checked_add(i32::from(common.margin.top))?
        .checked_add(i32::from(common.margin.bottom))?;
    let top = host.line_segs.first()?.vertical_pos.checked_add(offset)?;
    let bottom = top.checked_add(height)?;
    // 왼쪽 여백을 둔 문단은 줄이 그 여백에서 시작하고 그림 왼쪽 끝에서 끝난다.
    let line_left = host.line_segs.first()?.column_start;
    let band_width = left.checked_sub(line_left)?;
    if line_left < 0 || band_width <= 0 {
        return None;
    }
    let crosses = |line: &crate::model::paragraph::LineSeg| {
        line.column_start == line_left
            && i64::from(line.column_start) + i64::from(line.segment_width)
                >= i64::from(left) + i64::from(width)
    };

    let mut previous = i32::MIN;
    let mut crossed = false;
    for (index, para) in paragraphs.iter().enumerate().skip(para_idx) {
        if para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || (index > para_idx && para.column_type != ColumnBreakType::None)
            || para.line_segs.is_empty()
            || para.line_segs.iter().any(is_synthetic_line_seg)
        {
            return None;
        }
        for line in &para.line_segs {
            if line.vertical_pos >= previous {
                previous = line.vertical_pos;
                if line.vertical_pos < bottom
                    && line.vertical_pos.saturating_add(line.line_height) > top
                {
                    if !crosses(line) {
                        return None;
                    }
                    crossed = true;
                }
                continue;
            }
            if !crossed
                || line.vertical_pos != 0
                || line.column_start != line_left
                || line.segment_width != band_width
            {
                return None;
            }
            let targets = square_picture_wrap_band_target_paragraphs(
                paragraphs,
                index,
                0,
                height,
                line_left,
                line.segment_width,
            );
            return (!targets.is_empty()).then_some((
                ParagraphFloatPlacement {
                    flow: ParagraphFloatFlow::StoredPicture { next_flow_y: 0.0 },
                    anchor_y: -crate::renderer::hwpunit_to_px(offset, dpi),
                    stored_host_origin: None,
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top: 0.0,
                    occupied_bottom: 0.0,
                },
                (
                    targets,
                    crate::renderer::pagination::WrapAnchorRef {
                        anchor_para_index: para_idx,
                        anchor_cs: line_left,
                        anchor_sw: line.segment_width,
                        band_y_range: None,
                        host_line_start: None,
                    },
                ),
            ));
        }
    }
    None
}

/// 쪽 맨 위로 이월한 왼쪽 그림과 겹치는 자기 그림을 그 바깥 상자 아래로 민다.
///
/// 두 그림이 모두 겹침을 허용하지 않으면 뒤 그림은 앞 그림 아래에서 시작한다.
/// 반환값은 단 위끝에서 잰 새 앵커(px)이며 세로 오프셋은 배치가 다시 더한다.
pub(in crate::renderer::typeset) fn picture_below_page_start_picture(
    opened: &crate::model::image::Picture,
    own: &crate::model::image::Picture,
    host_top: f64,
    dpi: f64,
) -> Option<f64> {
    use crate::model::shape::{HorzAlign, HorzRelTo, TextWrap, VertAlign, VertRelTo};
    let square = |picture: &crate::model::image::Picture| {
        let common = &picture.common;
        !common.treat_as_char
            && !common.allow_overlap
            && common.text_wrap == TextWrap::Square
            && common.vert_rel_to == VertRelTo::Para
            && common.vert_align == VertAlign::Top
            && common.horz_rel_to == HorzRelTo::Column
            && common.horz_align == HorzAlign::Left
            && picture.caption.is_none()
    };
    if !square(opened) || !square(own) {
        return None;
    }
    let left = |picture: &crate::model::image::Picture| {
        crate::renderer::float_placement::signed_hwpunit(picture.common.horizontal_offset)
    };
    let right = |picture: &crate::model::image::Picture| {
        left(picture)
            + crate::renderer::layout::picture_flow_frame_size_hu(picture).0
            + i32::from(picture.common.margin.left)
            + i32::from(picture.common.margin.right)
    };
    if left(own) >= right(opened) || left(opened) >= right(own) {
        return None;
    }
    let bottom = hwpunit_to_px(
        crate::renderer::layout::picture_flow_frame_size_hu(opened).1
            + i32::from(opened.common.margin.top)
            + i32::from(opened.common.margin.bottom),
        dpi,
    );
    let offset = hwpunit_to_px(
        crate::renderer::float_placement::signed_hwpunit(own.common.vertical_offset),
        dpi,
    );
    (host_top + offset < bottom - 0.5).then_some(bottom - offset)
}

/// 다음 물리 쪽을 소유한 자리차지 그림의 저장 어울림 띠에 속하는 연속 문단을 찾는다.
///
/// 한 문단에 전폭 꼬리 줄과 `vpos=0` 재개 띠가 공존할 수 있으므로 첫 LineSeg만
/// 보지 않는다. 그림의 실제 세로 범위를 벗어나거나 cs/sw 계약이 달라지는 첫
/// 문단에서 멈춰, 뒤 일반 본문으로 어울림 앵커가 전파되지 않게 한다.
pub(in crate::renderer::typeset) fn square_picture_wrap_band_target_paragraphs(
    paragraphs: &[Paragraph],
    first_para_index: usize,
    band_start_vpos: i32,
    band_end_vpos: i32,
    expected_column_start: i32,
    expected_segment_width: i32,
) -> Vec<usize> {
    if band_end_vpos <= band_start_vpos {
        return Vec::new();
    }

    let mut targets = Vec::new();
    for (para_index, para) in paragraphs.iter().enumerate().skip(first_para_index) {
        let belongs_to_band = para.line_segs.iter().any(|seg| {
            band_start_vpos <= seg.vertical_pos
                && seg.vertical_pos < band_end_vpos
                && seg.column_start == expected_column_start
                && (i64::from(seg.segment_width) - i64::from(expected_segment_width)).abs() <= 200
        });
        if !belongs_to_band {
            break;
        }
        targets.push(para_index);
    }
    targets
}
