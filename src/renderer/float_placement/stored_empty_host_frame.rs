//! 다음 저장 줄이 닫는 빈 호스트 표의 프레임을 측정·배치에서 공유한다.

use crate::model::{
    control::Control,
    paragraph::{ColumnBreakType, LineSeg, Paragraph},
    shape::{CommonObjAttr, HorzRelTo, TextWrap, VertAlign, VertRelTo},
    table::Table,
};
use crate::renderer::{hwpunit_to_px, px_to_hwpunit};

use super::{is_para_topbottom_float, signed_hwpunit, ParagraphFloatFlow, ParagraphFloatPlacement};

/// 종이·쪽에 고정된 장식은 보이더라도 호스트의 글줄 흐름을 밀지 않는다.
pub(super) fn detached_overlay(common: &CommonObjAttr) -> bool {
    !common.treat_as_char
        && !common.flow_with_text
        && !common.affect_line_spacing
        && matches!(
            common.text_wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText
        )
        && matches!(common.vert_rel_to, VertRelTo::Paper | VertRelTo::Page)
        && matches!(common.horz_rel_to, HorzRelTo::Paper | HorzRelTo::Page)
}

fn single_flow_table(para: &Paragraph) -> bool {
    para.controls
        .iter()
        .filter(|c| matches!(c, Control::Table(_)))
        .count()
        == 1
        && para.controls.iter().all(|control| match control {
            // 쪽 감추기는 쪽 장식 표시만 바꾸며 흐름 상자를 만들지 않는다.
            Control::Table(_) | Control::PageHide(_) => true,
            // 구역의 첫 문단은 쪽 설정 선언을 표와 함께 소유한다. 이 선언들은 글줄 상자가
            // 없으므로 저장 줄이 닫는 개체는 여전히 표 하나다. 다단은 좌표계를 바꾼다.
            Control::SectionDef(_)
            | Control::PageNumberPos(_)
            | Control::Header(_)
            | Control::Footer(_) => true,
            Control::ColumnDef(column) => column.column_count <= 1,
            Control::NewNumber(number) => {
                number.number_type == crate::model::control::AutoNumberType::Page
            }
            Control::Shape(shape) => detached_overlay(shape.common()),
            Control::Picture(picture) => detached_overlay(&picture.common),
            _ => false,
        })
}

/// 표 아래 캡션이 바깥 상자에 더하는 세로 높이(HWPUNIT). 캡션이 없으면 0 이다.
///
/// 한/글은 아래 캡션을 표 본체와 바깥 아래 여백 사이에 `캡션 간격 + 캡션 줄` 로 둔다
/// (한글문서파일형식 39쪽 표 235: 저장 델타 10545 = 위 566 + 표 6193 + 간격 852 + 줄 950 +
/// 아래 1984). 저장 줄이 모두 한컴이 쓴 줄일 때만 그 높이를 읽는다. 위·왼쪽·오른쪽 캡션은
/// 표 본체 원점이나 폭을 바꾸는 다른 기하라 이 상자로 대체하지 않는다.
pub(crate) fn stored_bottom_caption_hu(table: &Table) -> Option<i64> {
    if table
        .caption
        .as_ref()
        .is_some_and(|caption| caption.direction != crate::model::shape::CaptionDirection::Bottom)
    {
        return None;
    }
    stored_vertical_caption_hu(table)
}

/// 위·아래 캡션이 원본 외곽 줄 상자에 포함한 높이와 본체 사이 간격.
/// 본체 원점의 방향은 caller가 유지하며 좌우 캡션으로 넓히지 않는다.
pub(crate) fn stored_vertical_caption_hu(table: &Table) -> Option<i64> {
    let Some(caption) = table.caption.as_ref() else {
        return Some(0);
    };
    if !matches!(
        caption.direction,
        crate::model::shape::CaptionDirection::Top | crate::model::shape::CaptionDirection::Bottom
    ) || caption.paragraphs.is_empty()
    {
        return None;
    }
    let mut height = 0i64;
    for para in &caption.paragraphs {
        let (first, last) = (para.line_segs.first()?, para.line_segs.last()?);
        if para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para
                .line_segs
                .iter()
                .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        {
            return None;
        }
        height = height.max(
            i64::from(last.vertical_pos) + i64::from(last.line_height)
                - i64::from(first.vertical_pos.min(0)),
        );
    }
    Some(i64::from(caption.spacing) + height)
}

fn stored_line(para: &Paragraph) -> Option<i32> {
    let line = para.line_segs.first()?;
    (line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty)
        .then_some(line.vertical_pos)
}

/// 글 없이 오프셋 없는 자리차지 표 하나와 줄 하나만 가진 문단의 그 표.
fn lone_empty_host_table(para: &Paragraph) -> Option<&Table> {
    match para.controls.as_slice() {
        [Control::Table(table)]
            if para.text.is_empty()
                && para.line_segs.len() == 1
                && is_para_topbottom_float(&table.common) =>
        {
            Some(table)
        }
        _ => None,
    }
}

/// 바깥 여백과 위아래 캡션까지 담은 저장 표 상자의 높이.
fn stored_outer_box_hu(table: &Table) -> Option<i64> {
    Some(
        i64::from(table.common.height)
            + i64::from(table.outer_margin_top)
            + i64::from(table.outer_margin_bottom)
            + stored_vertical_caption_hu(table)?,
    )
}

/// 쪽 맨 위에서 시작한 빈 앵커 표의 기준 줄이 표 상자 바로 아래에 저장되고 뒤 글 문단이 그 줄
/// 뒤에서 시작하면 그 줄 전진량. 뒤 문단의 앞 간격은 사다리에 더 남는다(문서 #744 84쪽, 한/글 2020
/// Print: 기준 줄 40852 = 캡션 1750 + 표 39102, 뒤 문단 44262 = 40852 + 1050 + 860 + 앞 간격 1500). 표의 세로 오프셋은 상자 위에 더 놓인다
/// (96쪽: 31733 = 오프셋 150 + 캡션 3370 + 표 28213).
pub(super) fn page_top_table_host_line_advance_hu(
    host: &Paragraph,
    next: &Paragraph,
) -> Option<i32> {
    let table = lone_empty_host_table(host)
        .filter(|table| signed_hwpunit(table.common.vertical_offset) >= 0)?;
    let line = host.line_segs.first()?;
    let advance = line.line_height.checked_add(line.line_spacing)?;
    let own = i64::from(stored_line(host)?);
    (advance > 0
        && next.controls.is_empty()
        && !next.text.trim().is_empty()
        && next.column_type == ColumnBreakType::None
        && (own
            - i64::from(signed_hwpunit(table.common.vertical_offset))
            - stored_outer_box_hu(table)?)
        .abs()
            <= 1
        && i64::from(stored_line(next)?) >= own + i64::from(advance))
    .then_some(advance)
}

/// 빈 앵커 표 아래의 기준 줄이 다음 빈 앵커 표 위에 통째로 남은 저장 형상이면 그 줄 전진량.
///
/// 기준 줄은 제 표의 상자 바로 아래에 저장된다. 다음 표의 기준 줄까지의 차가 `이 줄 + 다음 표의
/// 바깥 상자(캡션 포함)`와 같으면 이 줄은 두 표 사이에 있다(문서 #744 91쪽, 한/글 2020 Print:
/// 39312 = 19525 + 줄 1050 + 줄간격 524 + 캡션 3370 + 표 14843).
pub(super) fn stacked_table_host_line_advance_hu(
    host: &Paragraph,
    next: &Paragraph,
) -> Option<i32> {
    let unshifted =
        |para| lone_empty_host_table(para).filter(|table| table.common.vertical_offset == 0);
    let (own, following) = (unshifted(host)?, unshifted(next)?);
    let (own_line, next_line) = (stored_line(host)?, stored_line(next)?);
    let line = host.line_segs.first()?;
    let advance = line.line_height.checked_add(line.line_spacing)?;
    (next.column_type == ColumnBreakType::None
        && advance > 0
        && i64::from(own_line) >= stored_outer_box_hu(own)? - 1
        && (i64::from(next_line)
            - i64::from(own_line)
            - i64::from(advance)
            - stored_outer_box_hu(following)?)
        .abs()
            <= 1)
        .then_some(advance)
}

/// 본문이 없는 단일 표 호스트에서 다음 저장 줄이 오프셋 없는 바깥 상자를 닫는다.
/// 음수 오프셋이 위 여백 안에 있고 같은 단의 저장 줄이 전진한 경우에만
/// 바깥 상자의 위 여백을 표 본체의 시작으로 사용한다. 상자는 문단 윗변(저장 줄 − 앞 간격)에서
/// 시작한다(03791 pi=37: 5520 − 1500 + 566 + 11577 + 566 = 16729).
pub(crate) fn stored_outer_box_owns_negative_offset(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    host_vpos: i32,
    next_vpos: i32,
    spacing_before_hu: i64,
) -> bool {
    let ([anchor], Some(next)) = (host.line_segs.as_slice(), successor.line_segs.first()) else {
        return false;
    };
    let offset = signed_hwpunit(table.common.vertical_offset);
    let top = i32::from(table.outer_margin_top);
    let bottom = i32::from(table.outer_margin_bottom);
    offset < 0
        && offset >= -top
        && bottom >= 0
        && host.text.is_empty()
        && matches!(host.controls.as_slice(), [Control::Table(_)])
        && (host.column_type == ColumnBreakType::None
            || (host.column_type == ColumnBreakType::Page
                && host_vpos == 0
                && spacing_before_hu == 0))
        && successor.column_type == ColumnBreakType::None
        && is_para_topbottom_float(&table.common)
        && table.common.flow_with_text
        && table.common.vert_align == VertAlign::Top
        && matches!(
            table.common.horz_rel_to,
            HorzRelTo::Column | HorzRelTo::Para
        )
        && table.caption.is_none()
        && table.common.height > 0
        && table.common.height <= i32::MAX as u32
        && anchor.segment_width == 0
        && anchor.line_height > 0
        && next.line_height > 0
        && next.tag & (LineSeg::TAG_FIRST_LINE_OF_PAGE | LineSeg::TAG_FIRST_LINE_OF_COLUMN) == 0
        && (anchor.column_start == next.column_start
            // An explicit page break fixes the vertical origin even when the
            // next paragraph has a different horizontal indent.
            || (host.column_type == ColumnBreakType::Page && host_vpos == 0 && spacing_before_hu == 0))
        && i64::from(host_vpos) >= spacing_before_hu
        && i64::from(next_vpos) - i64::from(host_vpos) + spacing_before_hu
            == i64::from(table.common.height) + i64::from(top) + i64::from(bottom)
}

/// The first coanchored table can precede its own empty host line. A saved
/// line immediately below its complete outer box authenticates that leading
/// space; fitting only the table would leave it on the preceding page.
pub(crate) fn coanchored_host_restarts_page(
    previous: &Paragraph,
    host: &Paragraph,
    body_height: i32,
) -> bool {
    if !super::is_textless_coanchored_float_host(host)
        || host.column_type != ColumnBreakType::None
        || host.line_segs.len() != 1
    {
        return false;
    }
    let Some(table) = host.controls.iter().find_map(|control| match control {
        Control::Table(table) if is_para_topbottom_float(&table.common) => Some(table.as_ref()),
        _ => None,
    }) else {
        return false;
    };
    let Some(caption) = stored_bottom_caption_hu(table) else {
        return false;
    };
    let leading = i64::from(table.outer_margin_top)
        + i64::from(table.common.height)
        + caption
        + i64::from(table.outer_margin_bottom);
    let (Some(host_vpos), Some(_)) = (stored_line(host), stored_line(previous)) else {
        return false;
    };
    let line = &host.line_segs[0];
    let Some(last) = previous.line_segs.last() else {
        return false;
    };
    if previous.line_segs.iter().any(|line| {
        line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || line.line_height <= 0
            || line.line_spacing < 0
    }) || i64::from(host_vpos) != leading
    {
        return false;
    }
    crate::renderer::stored_frame_boundary::saved_positive_frame_reset(
        Some((
            last.vertical_pos,
            last.vertical_pos
                .saturating_add(last.line_height)
                .saturating_add(last.line_spacing),
        )),
        line,
        body_height,
    )
}

/// 음수 앵커 표가 호스트의 저장 줄 바로 위에서 닫히고, 다음 표의
/// 양수 앵커는 같은 쪽 본문을 벗어난다. 공백 줄은 첫 표와 함께 점유한다.
pub(in crate::renderer) struct StoredLeadingFloatFrame {
    pub previous_end: f64,
    pub restart: bool,
    pub placements: [ParagraphFloatPlacement; 2],
}

impl StoredLeadingFloatFrame {
    pub(in crate::renderer) fn resolve(
        previous: &Paragraph,
        host: &Paragraph,
        measured_height: impl Fn(usize, &Table) -> Option<f64>,
        body_px: f64,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        dpi: f64,
    ) -> Option<Self> {
        let [Control::Table(first), Control::Table(second)] = host.controls.as_slice() else {
            return None;
        };
        if host.column_type != ColumnBreakType::None
            || signed_hwpunit(first.common.vertical_offset) >= 0
            || signed_hwpunit(second.common.vertical_offset) <= 0
            || !super::coanchored_float_overlaps_preceding_horizontally(host, 1)
            || !host
                .text
                .chars()
                .any(|ch| ch > '\u{001f}' && ch.is_whitespace())
            || super::para_has_non_whitespace_text(host)
            || !super::para_has_non_whitespace_text(previous)
            || !previous
                .controls
                .iter()
                .all(crate::renderer::control_is_body_flow_neutral_marker)
        {
            return None;
        }
        // 하나의 글자 모양을 쓰는 저장 줄은 실제 조판에 쓰는 글자·문단
        // 모양으로 독립 확인한다. 확장 제어 문자만으로는 공백 줄을 만들지 않는다.
        fn confirmed_line<'a>(
            para: &'a Paragraph,
            styles: &crate::renderer::style_resolver::ResolvedStyleSet,
            dpi: f64,
        ) -> Option<&'a LineSeg> {
            let [line] = para.line_segs.as_slice() else {
                return None;
            };
            let [run] = para.char_shapes.as_slice() else {
                return None;
            };
            let style = styles.para_styles.get(para.para_shape_id as usize)?;
            let size = styles
                .char_styles
                .get(run.char_shape_id as usize)?
                .font_size;
            let metrics = crate::renderer::composer::frame_metrics_for_line(
                size,
                size,
                style.line_spacing_type,
                style.line_spacing,
                dpi,
            );
            (stored_line(para).is_some()
                && size > 0.0
                && style.spacing_before == 0.0
                && style.spacing_after == 0.0
                && line.line_height == metrics.line_height
                && line.text_height == metrics.text_height
                && line.line_spacing == metrics.line_spacing)
                .then_some(line)
        }
        let previous_line = confirmed_line(previous, styles, dpi)?;
        let host_line = confirmed_line(host, styles, dpi)?;
        if previous_line.vertical_pos < 0
            || previous_line.line_spacing < 0
            || host_line.line_height <= 0
            || previous_line.column_start != host_line.column_start
            || host_line.segment_width <= 0
            || previous_line.segment_width != host_line.segment_width
        {
            return None;
        }
        let body = (body_px * 7200.0 / dpi).round() as i32;
        let incoming = previous_line
            .vertical_pos
            .checked_add(previous_line.line_height)?
            .checked_add(previous_line.line_spacing)?;
        let host_top = host_line.vertical_pos;
        let mut heights = [0; 2];
        for (i, table) in [first, second].into_iter().enumerate() {
            let h = signed_hwpunit(table.common.height);
            if !is_para_topbottom_float(&table.common)
                || table.common.vert_align != VertAlign::Top
                || table.common.horz_rel_to != HorzRelTo::Column
                || !table.common.flow_with_text
                || table.common.allow_overlap
                || table.caption.is_some()
                || h <= 0
                || (measured_height(i, table)? * 7200.0 / dpi).round() != f64::from(h)
            {
                return None;
            }
            heights[i] = h;
        }
        let first_box = i32::from(first.outer_margin_top)
            .checked_add(heights[0])?
            .checked_add(i32::from(first.outer_margin_bottom))?;
        let first_end = first_box.checked_add(host_line.line_height)?;
        let following_top = i32::from(second.outer_margin_top);
        let following_bottom = following_top.checked_add(heights[1])?;
        // 줄의 하단까지 들어가야 첫 표를 수용한다. 뒤 표의 아래 바깥
        // 여백은 흐름에 예약하지만 종이 안에 들어가는 본체를 밀지는 않는다.
        if host_top != first_box
            || first_end > body
            || incoming > body
            || host_top.checked_add(signed_hwpunit(second.common.vertical_offset))? < body
            || following_bottom > body
            || first_end.checked_add(following_bottom)? <= body
        {
            return None;
        }
        let restart = incoming.checked_add(first_end)? > body;
        let origin = if restart { 0 } else { incoming };
        let placement = |anchor: i32, top, bottom, host: Option<i32>| ParagraphFloatPlacement {
            flow: ParagraphFloatFlow::NextLine,
            anchor_y: hwpunit_to_px(anchor, dpi),
            stored_host_origin: host.map(|y| hwpunit_to_px(y, dpi)),
            stored_successor_line_origin: None,
            table_left: None,
            table_top: hwpunit_to_px(top, dpi),
            occupied_bottom: hwpunit_to_px(bottom, dpi),
        };
        Some(Self {
            previous_end: hwpunit_to_px(incoming, dpi),
            restart,
            placements: [
                placement(
                    origin,
                    origin.checked_add(i32::from(first.outer_margin_top))?,
                    origin.checked_add(first_end)?,
                    Some(origin.checked_add(host_top)?),
                ),
                placement(
                    0,
                    following_top,
                    following_bottom.checked_add(i32::from(second.outer_margin_bottom))?,
                    None,
                ),
            ],
        })
    }
}

impl ParagraphFloatPlacement {
    /// 이어받기 표 옆의 빈 저장 줄 사다리가 본문 끝에서 한 번만 재시작하면
    /// 뒤 본문과 자리차지 표의 첫 줄은 그 새 쪽의 상대 원점을 소유한다.
    pub(crate) fn stored_overlay_guide_successor_origin(
        paragraphs: &[Paragraph],
        anchor: usize,
        successor: usize,
        body_height: f64,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        dpi: f64,
    ) -> Option<f64> {
        if anchor.checked_add(1)? >= successor {
            return None;
        }
        let host = paragraphs.get(anchor)?;
        let [Control::Table(source)] = host.controls.as_slice() else {
            return None;
        };
        if !host.text.is_empty()
            || !matches!(
                source.common.text_wrap,
                TextWrap::InFrontOfText | TextWrap::BehindText
            )
            || source.common.treat_as_char
            || source.common.vert_rel_to != VertRelTo::Para
            || source.common.vert_align != VertAlign::Top
            || source.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
        {
            return None;
        }
        let tail = paragraphs.get(successor)?;
        let blank = |para: &Paragraph| para.text.chars().all(char::is_whitespace);
        match tail.controls.as_slice() {
            [] if !blank(tail) => (),
            [Control::Table(table)]
                if blank(tail)
                    && is_para_topbottom_float(&table.common)
                    && table.common.vert_rel_to == VertRelTo::Para
                    && table.common.vert_align == VertAlign::Top => {}
            _ => return None,
        }

        let body = px_to_hwpunit(body_height, dpi);
        let mut previous_ink_end = None;
        let mut previous_advance_end = 0i32;
        let mut reset = false;
        for (index, paragraph) in paragraphs.get(anchor..=successor)?.iter().enumerate() {
            let [line] = paragraph.line_segs.as_slice() else {
                return None;
            };
            let top = stored_line(paragraph)?;
            let style = styles.para_styles.get(paragraph.para_shape_id as usize)?;
            if paragraph.column_type != ColumnBreakType::None
                || (index > 0
                    && index < successor - anchor
                    && (!blank(paragraph) || !paragraph.controls.is_empty()))
                || top < 0
                || line.line_height <= 0
                || line.line_spacing < 0
                || !style.spacing_before.is_finite()
                || !style.spacing_after.is_finite()
                || style.spacing_before < 0.0
                || style.spacing_after < 0.0
            {
                return None;
            }
            let before = px_to_hwpunit(style.spacing_before, dpi);
            if let Some(ink) = previous_ink_end {
                let expected = previous_advance_end.checked_add(before)?;
                if top != expected {
                    if reset
                        || top != before
                        || ink > body
                        || expected.checked_add(line.line_height)? <= body
                    {
                        return None;
                    }
                    reset = true;
                }
            }
            let ink_end = top.checked_add(line.line_height)?;
            previous_ink_end = Some(ink_end);
            previous_advance_end = ink_end
                .checked_add(line.line_spacing)?
                .checked_add(px_to_hwpunit(style.spacing_after, dpi))?;
            if index == successor - anchor {
                return (reset && ink_end <= body)
                    .then_some(hwpunit_to_px(top.checked_sub(before)?, dpi));
            }
        }
        None
    }

    /// 표 이어받기 옆의 빈 저장 줄 사다리가 새 쪽의 앵커 축을 닫는다.
    /// 이전 쪽의 마지막 줄간격은 새 쪽 호스트의 원점에 재가산하지 않는다.
    pub(crate) fn from_stored_overlay_guide_chain(
        paragraphs: &[Paragraph],
        anchor: usize,
        host: usize,
        flow: f64,
        body_height: f64,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        dpi: f64,
    ) -> Option<Self> {
        let source = paragraphs.get(anchor)?;
        let para = paragraphs.get(host)?;
        let [Control::Table(table)] = para.controls.as_slice() else {
            return None;
        };
        let [Control::Table(owner)] = source.controls.as_slice() else {
            return None;
        };
        let overlay = |table: &Table| {
            !table.common.treat_as_char
                && matches!(
                    table.common.text_wrap,
                    TextWrap::InFrontOfText | TextWrap::BehindText
                )
                && table.common.vert_rel_to == VertRelTo::Para
                && table.common.vert_align == VertAlign::Top
        };
        if anchor >= host
            || !overlay(table)
            || !overlay(owner)
            || !source.text.is_empty()
            || source.line_segs.len() != 1
            || !para.text.is_empty()
            || para.line_segs.len() != 1
            || !flow.is_finite()
            || !body_height.is_finite()
        {
            return None;
        }
        stored_line(source)?;
        let mut previous = source.line_segs.first()?;
        if previous.line_height <= 0 || previous.line_spacing < 0 {
            return None;
        }
        let body = px_to_hwpunit(body_height, dpi);
        let mut reset = false;
        for index in anchor + 1..=host {
            let paragraph = paragraphs.get(index)?;
            if !paragraph.text.is_empty()
                || paragraph.line_segs.len() != 1
                || paragraph.column_type != ColumnBreakType::None
                || (index < host && !paragraph.controls.is_empty())
            {
                return None;
            }
            stored_line(paragraph)?;
            let style = styles.para_styles.get(paragraph.para_shape_id as usize)?;
            // 줄 상자와 후행 간격으로 닫힌 축이다. 별도 문단 간격을
            // 같은 높이로 추정하거나 새 호스트의 앞 간격에 중복 반영하지 않는다.
            if style.spacing_before != 0.0 || style.spacing_after != 0.0 {
                return None;
            }
            let line = &paragraph.line_segs[0];
            if line.line_height <= 0 || line.line_spacing < 0 {
                return None;
            }
            let ink_end = previous.vertical_pos.checked_add(previous.line_height)?;
            let end = ink_end.checked_add(previous.line_spacing)?;
            if line.vertical_pos != end {
                // 줄의 내용은 앞 쪽에 들어가고 후행 간격만 쪽 끝에서 닫힌다.
                if reset || line.vertical_pos != 0 || ink_end > body || end <= body {
                    return None;
                }
                reset = true;
            }
            previous = line;
        }
        let origin = hwpunit_to_px(previous.vertical_pos, dpi);
        if !reset
            || origin < flow
            || previous.vertical_pos.checked_add(previous.line_height)? > body
        {
            return None;
        }
        Some(Self {
            flow: ParagraphFloatFlow::NextLine,
            anchor_y: origin,
            stored_host_origin: Some(origin),
            stored_successor_line_origin: None,
            table_left: None,
            table_top: origin
                + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi)
                + hwpunit_to_px(i32::from(table.outer_margin_top), dpi),
            // 장식 개체는 뒤 본문의 줄 흐름을 점유하지 않는다.
            occupied_bottom: origin,
        })
    }

    /// 원본 빈 겹침 호스트의 앞 간격은 글줄 앵커가 소유한다.
    /// 앞 가시 줄의 저장 끝과 현재 흐름이 같을 때 개체는 그 원점의 바깥 위 여백에서 열린다.
    pub(crate) fn from_stored_empty_overlay_host(
        previous: &Paragraph,
        para: &Paragraph,
        table: &Table,
        origin: f64,
        spacing_before: f64,
        page_base_hu: i32,
        dpi: f64,
    ) -> Option<Self> {
        let visible = |p: &Paragraph| {
            p.text
                .chars()
                .any(|c| !c.is_whitespace() && !c.is_control() && c != '\u{FFFC}')
        };
        if !single_flow_table(para)
            || visible(para)
            || !visible(previous)
            || !previous.controls.is_empty()
            || table.common.treat_as_char
            || !table.common.flow_with_text
            || !matches!(
                table.common.text_wrap,
                TextWrap::InFrontOfText | TextWrap::BehindText
            )
            || table.common.vert_rel_to != VertRelTo::Para
            || table.common.vert_align != VertAlign::Top
            || signed_hwpunit(table.common.vertical_offset) < 0
            || table.caption.is_some()
            || para.line_segs.len() != 1
            || previous.stored_text_partition_is_dirty()
            || previous.cell_format_vpos_dirty
            || !origin.is_finite()
            || !spacing_before.is_finite()
            || spacing_before < 0.0
        {
            return None;
        }
        let host = stored_line(para)?;
        stored_line(previous)?;
        let last = previous.line_segs.last()?;
        if last.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || last.line_height <= 0
            || last.line_spacing < 0
        {
            return None;
        }
        let previous_end = i64::from(last.vertical_pos)
            + i64::from(last.line_height)
            + i64::from(last.line_spacing);
        let before_hu = i64::from(px_to_hwpunit(spacing_before, dpi));
        let relative_end = previous_end - i64::from(page_base_hu);
        if previous_end + before_hu != i64::from(host)
            || (origin * 7200.0 / dpi - relative_end as f64).abs() > 2.0
        {
            return None;
        }
        let top = origin
            + (i64::from(signed_hwpunit(table.common.vertical_offset))
                + i64::from(table.outer_margin_top)) as f64
                * dpi
                / 7200.0;
        Some(Self {
            flow: ParagraphFloatFlow::NextLine,
            anchor_y: origin,
            stored_host_origin: None,
            stored_successor_line_origin: None,
            table_left: None,
            table_top: top,
            occupied_bottom: top,
        })
    }
}

/// 저장 호스트 앞 간격을 제외한 원점부터 다음 줄까지가 선언 본체·오프셋·
/// 바깥 여백을 정확히 포함할 때만 그 상자를 수용한다. 선언 높이가 같다는
/// 사실만으로 문단 뒤 간격이나 호스트 줄 높이를 추가하지 않는다.
pub(super) fn from_stored_ladder(
    para: &Paragraph,
    next: &Paragraph,
    table: &Table,
    origin: f64,
    spacing_before: f64,
    measured_table_height: f64,
    origin_closes_float_frame: bool,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    from_ladder(
        para,
        next,
        table,
        origin,
        spacing_before,
        measured_table_height,
        origin_closes_float_frame,
        dpi,
        false,
    )
}

/// 원본 사다리가 증명한 간격 소유는 보존하되 본체는 현재 재조판 높이를 쓴다.
pub(super) fn from_reflowed_ladder(
    para: &Paragraph,
    next: &Paragraph,
    table: &Table,
    origin: f64,
    spacing_before: f64,
    measured_table_height: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    from_ladder(
        para,
        next,
        table,
        origin,
        spacing_before,
        measured_table_height,
        false,
        dpi,
        true,
    )
}

fn from_ladder(
    para: &Paragraph,
    next: &Paragraph,
    table: &Table,
    origin: f64,
    spacing_before: f64,
    measured_table_height: f64,
    origin_closes_float_frame: bool,
    dpi: f64,
    reflowed: bool,
) -> Option<ParagraphFloatPlacement> {
    let paragraph_square = !table.common.treat_as_char
        && table.common.text_wrap == TextWrap::Square
        && table.common.vert_rel_to == VertRelTo::Para;
    if !single_flow_table(para)
        || para
            .text
            .chars()
            .any(|c| !c.is_whitespace() && !c.is_control() && c != '\u{FFFC}')
        || !(is_para_topbottom_float(&table.common) || paragraph_square)
        || next.column_type != ColumnBreakType::None
        || table.common.vert_align != VertAlign::Top
        || !origin.is_finite()
        || !spacing_before.is_finite()
        || spacing_before < 0.0
        || !measured_table_height.is_finite()
        || measured_table_height < 0.0
    {
        return None;
    }
    let caption_hu = stored_bottom_caption_hu(table)?;
    let declared = hwpunit_to_px(
        (i64::from(table.common.height.min(i32::MAX as u32)) + caption_hu) as i32,
        dpi,
    );
    if !reflowed && (measured_table_height - declared).abs() > 1.0 {
        return None;
    }
    let host_vpos = stored_line(para)?;
    let next_vpos = stored_line(next)?;
    let spacing_before_hu = px_to_hwpunit(spacing_before, dpi) as i64;
    let offset = signed_hwpunit(table.common.vertical_offset);
    // #10522 223쪽: 저장 쪽 첫 빈 호스트의 바깥 상자는 후속 줄에서 정확히
    // 닫힌다. 이월 전 문단의 양수 오프셋을 새 쪽에서 다시 소비하지 않는다.
    let opening_offset_consumed = !reflowed
        && offset > 0
        && origin == 0.0
        && host_vpos == 0
        && spacing_before_hu == 0
        && is_para_topbottom_float(&table.common)
        && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
        && table.caption.is_none()
        && para.text.is_empty()
        && matches!(para.controls.as_slice(), [Control::Table(_)])
        && matches!(para.line_segs.as_slice(), [line] if line.segment_width == 0)
        && px_to_hwpunit(measured_table_height, dpi) as i64 == i64::from(table.common.height)
        && i64::from(next_vpos)
            == i64::from(table.common.height)
                + i64::from(table.outer_margin_top)
                + i64::from(table.outer_margin_bottom);
    let positioned_offset = if opening_offset_consumed {
        0
    } else if offset >= 0 {
        offset
    } else if !reflowed
        && px_to_hwpunit(measured_table_height, dpi) as i64 == i64::from(table.common.height)
        && stored_outer_box_owns_negative_offset(
            para,
            next,
            table,
            host_vpos,
            next_vpos,
            spacing_before_hu,
        )
    {
        0
    } else {
        return None;
    };
    let physical_hu = i64::from(positioned_offset)
        + i64::from(table.outer_margin_top)
        + i64::from(table.common.height.min(i32::MAX as u32))
        + caption_hu
        + i64::from(table.outer_margin_bottom);
    let delta = i64::from(next_vpos) - i64::from(host_vpos);
    if delta <= 0 {
        return None;
    }
    // 원점은 문단 위끝이다. host 앞 간격이 적용되면 저장 줄은 그만큼 아래라 `델타 = 상자 −
    // 앞 간격` 이다. [#8149] 바로 앞 항목이 빈 host 자리차지 표 상자로 끝나 원점이 그 상자
    // 끝이면, 한/글은 이 host 의 앞 간격을 두지 않아 문단 위끝이 곧 저장 줄이고 `델타 = 상자`
    // 다(한글문서파일형식 39쪽 표 235: 앞은 표 234 조각, 정본 첫 행 255.4 = 줄 + 위 여백 566HU
    // + 칸 여백). 원점이 그 상자 끝이 아니면(글 host 의 밴드 뒤 — 156160455 7쪽 pi=71) 커서가
    // 저장 줄에 있다는 근거가 없으므로 이 등식으로 받지 않는다. 두 경우 모두 다음 저장 줄이
    // 상자 바닥이다.
    let applied = (delta - (physical_hu - spacing_before_hu)).abs() <= 2;
    let absorbed = origin_closes_float_frame && (delta - physical_hu).abs() <= 2;
    if !applied && !absorbed {
        return None;
    }
    // 점유 하단은 그림 원점이 아니라 다음 저장 줄이 닫는 전체 프레임이다.
    // 닫힌 등식과 동일한 저장 출처를 사용해 실제 본체 윗변을 정한다.
    // HWP5 앵커의 원점을 HWPX object frame의 위 여백으로 바꾸지 않는다.
    // 저장 등식이 없는 기존 앵커는 이 경로에 들어오지 않는다.
    let table_top = origin
        + (i64::from(positioned_offset)
            + crate::renderer::stored_float_anchor::stored_outer_box_table_top_hu(table))
            as f64
            * dpi
            / 7200.0;
    let occupied_bottom = origin
        + physical_hu as f64 * dpi / 7200.0
        + if reflowed {
            measured_table_height - declared
        } else {
            0.0
        };
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::Exclusion,
        anchor_y: origin,
        stored_host_origin: None,
        stored_successor_line_origin: Some(occupied_bottom),
        table_left: None,
        table_top,
        occupied_bottom,
    })
}

/// 줄만 앞 쪽에 남기고 표만 다음 쪽 위로 넘어간 연속 자리차지 표 묶음의 `(첫 문단, 끝 문단 다음)`.
///
/// 호스트마다 보이는 글자가 없고 저장 줄이 한 줄 전진으로 이어지면 그 줄들은 앞 쪽의 사다리다.
/// 뒤 문단이 새 쪽에서 `표 바깥 상자(캡션 포함)의 합` 에 다시 시작하면 표들은 세로 오프셋 없이
/// 새 쪽 맨 위부터 쌓인다(문서 이슈 #890 111쪽: 호스트 줄 62437·64417, 상자 16117 + 19317 =
/// 다음 문단 35434. 둘째 표의 오프셋 1500 은 어느 자리에도 없다).
///
/// 한 호스트가 표를 여럿 가지면 제어 순서대로 쌓인다. 앞 형제가 있는 표의 오프셋은 음수일 수 있고,
/// 역시 새 쪽 자리에는 쓰이지 않는다(문서 이슈 #594 129쪽: 호스트 줄 38503·40103, 상자
/// 13501 + 12154 + 12004 = 다음 문단 37659. 셋째 표의 오프셋은 -36353 이다).
pub(crate) fn stored_relocated_table_stack(
    paragraphs: &[Paragraph],
    index: usize,
) -> Option<(usize, usize)> {
    let member = |para: &Paragraph| -> Option<(i64, i64, i64)> {
        let [line] = para.line_segs.as_slice() else {
            return None;
        };
        if para.controls.is_empty()
            || !para.text.chars().all(char::is_whitespace)
            || line.line_height <= 0
            || line.line_spacing < 0
        {
            return None;
        }
        let top = i64::from(stored_line(para)?);
        let mut outer = 0;
        for (order, control) in para.controls.iter().enumerate() {
            let Control::Table(table) = control else {
                return None;
            };
            if !is_para_topbottom_float(&table.common)
                || !table.common.flow_with_text
                || table.common.allow_overlap
                || table.common.vert_align != VertAlign::Top
                || (order == 0 && signed_hwpunit(table.common.vertical_offset) < 0)
                || table.common.height == 0
                || table.common.height > i32::MAX as u32
                || table.outer_margin_top < 0
                || table.outer_margin_bottom < 0
            {
                return None;
            }
            outer += i64::from(table.outer_margin_top)
                + stored_vertical_caption_hu(table)?
                + i64::from(table.common.height)
                + i64::from(table.outer_margin_bottom);
        }
        Some((
            top,
            top + i64::from(line.line_height) + i64::from(line.line_spacing),
            outer,
        ))
    };
    let mut current = member(paragraphs.get(index)?)?;
    let mut stack = current.2;
    let mut start = index;
    let mut following = current.0;
    while let Some(previous) = start
        .checked_sub(1)
        .and_then(|before| member(&paragraphs[before]))
        .filter(|previous| previous.1 == following)
    {
        start -= 1;
        following = previous.0;
        stack += previous.2;
    }
    let mut end = index + 1;
    while let Some(next) = paragraphs
        .get(end)
        .and_then(&member)
        .filter(|next| next.0 == current.1)
    {
        end += 1;
        stack += next.2;
        current = next;
    }
    let successor = paragraphs.get(end)?;
    let restart = i64::from(stored_line(successor)?);
    let tables: usize = paragraphs[start..end]
        .iter()
        .map(|p| p.controls.len())
        .sum();
    (tables > 1
        && successor.controls.is_empty()
        && successor.column_type == ColumnBreakType::None
        && restart < current.0
        && restart == stack)
        .then_some((start, end))
}

/// 쪽을 닫는 빈 호스트의 문단 기준 어울림 표가 문단 윗변에서 내려가는 저장 세로 오프셋.
/// 뒤 문단이 새 쪽에서 시작해 표 옆 차선도 표 아래 흐름도 없으므로 오프셋은 표 원점만 옮긴다
/// (문서 이슈 #546 219쪽: 호스트 줄 10200 + 오프셋 1196 + 캡션 1850 = 표 윗변).
pub(crate) fn stored_page_closing_square_offset_hu(
    host: &Paragraph,
    next: Option<&Paragraph>,
    table: &Table,
) -> Option<i32> {
    let offset = signed_hwpunit(table.common.vertical_offset);
    let next = next?;
    (offset > 0
        && host.text.is_empty()
        && matches!(host.controls.as_slice(), [Control::Table(_)])
        && host.line_segs.len() == 1
        && !table.common.treat_as_char
        && table.common.text_wrap == TextWrap::Square
        && table.common.vert_rel_to == VertRelTo::Para
        && table.common.vert_align == VertAlign::Top
        && stored_line(host)? > 0
        && stored_line(next)? < stored_line(host)?)
    .then_some(offset)
}

/// 새 쪽을 여는 표 호스트 문단의 저장 첫 줄이 쪽 위에 놓인 표 바깥 상자 바로 아래인가.
/// 앞 문단보다 vpos 가 되감겨(쪽 경계) 있고, 첫 줄 vpos 가 표의 「바깥 위 + 캡션 + 높이 + 바깥
/// 아래」와 정확히 같으면 앞 쪽 앵커가 오프셋을 이미 썼으므로 0 을, 거기에 문단 기준 오프셋을
/// 더한 값과 같으면 새 쪽에서 살아 있는 그 오프셋(HWPUNIT)을 돌려준다. 문단 기준 오프셋이 음수가
/// 아닌 자리차지 표 하나만 가진 저장 문단에 한한다.
pub(crate) fn stored_page_opening_host_below_table(
    para: &Paragraph,
    previous: Option<&Paragraph>,
    table: &Table,
) -> Option<i32> {
    let stored = |p: &Paragraph| {
        !p.stored_text_partition_is_dirty()
            && !p.cell_format_vpos_dirty
            && !p.line_segs.is_empty()
            && p.line_segs
                .iter()
                .all(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
    };
    let previous = previous?;
    let offset = signed_hwpunit(table.common.vertical_offset);
    if !stored(para)
        || !stored(previous)
        || para.controls.len() != 1
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || offset < 0
        || !para
            .line_segs
            .windows(2)
            .all(|w| w[1].vertical_pos > w[0].vertical_pos)
    {
        return None;
    }
    let first = i64::from(para.line_segs[0].vertical_pos);
    let previous_last = i64::from(previous.line_segs.last().map_or(0, |seg| seg.vertical_pos));
    let outer_box = i64::from(table.outer_margin_top)
        + stored_vertical_caption_hu(table)?
        + i64::from(table.common.height)
        + i64::from(table.outer_margin_bottom);
    if first >= previous_last {
        None
    } else if first == outer_box {
        Some(0)
    } else {
        (first == outer_box + i64::from(offset)).then_some(offset)
    }
}

impl ParagraphFloatPlacement {
    /// 글자 없는 기준 줄과 그 뒤 문단이 세로 오프셋이 만든 표 위 틈에 놓이고, 틈 다음 문단(`after_gap`)의
    /// 저장 줄이 기준 줄에서 잰 표 바깥 상자(캡션 포함)의 아래끝이다. 그 두 줄은 표 아래에서 다시
    /// 세지 않는다(문서 #730 59쪽: 7920 + 3990 + 캡션 1950 + 21206 = 35066).
    pub(crate) fn from_gap_host(
        host: &Paragraph,
        after_gap: &Paragraph,
        table: &Table,
        origin: f64,
        measured_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        let offset = i64::from(signed_hwpunit(table.common.vertical_offset));
        if !single_flow_table(host)
            || host
                .text
                .chars()
                .any(|c| !c.is_whitespace() && !c.is_control() && c != '\u{FFFC}')
            || !is_para_topbottom_float(&table.common)
            || table.common.vert_align != VertAlign::Top
            || offset <= 0
            || table.common.height == 0
            || table.common.height > i32::MAX as u32
            || table.outer_margin_top < 0
            || table.outer_margin_bottom < 0
            || !(origin.is_finite() && origin >= 0.0 && dpi > 0.0)
        {
            return None;
        }
        let [line] = host.line_segs.as_slice() else {
            return None;
        };
        if i64::from(line.line_height) > offset {
            return None;
        }
        let declared = i64::from(table.common.height) + stored_vertical_caption_hu(table)?;
        let unit = dpi / 7200.0;
        if (measured_height - declared as f64 * unit).abs() > unit {
            return None;
        }
        let outer_top = offset + i64::from(table.outer_margin_top);
        let physical = outer_top + declared + i64::from(table.outer_margin_bottom);
        let delta = i64::from(stored_line(after_gap)?) - i64::from(stored_line(host)?);
        if (delta - physical).abs() > 2 {
            return None;
        }
        let occupied_bottom = origin + physical as f64 * unit;
        Some(Self {
            flow: ParagraphFloatFlow::Exclusion,
            anchor_y: origin,
            stored_host_origin: Some(origin),
            stored_successor_line_origin: Some(occupied_bottom),
            table_left: None,
            table_top: origin + outer_top as f64 * unit,
            occupied_bottom,
        })
    }

    /// 앞 문단과 다음 문단이 표 외곽과 표 뒤의 빈 호스트 줄을 각각 닫는다.
    /// 호스트의 저장 위치를 표 앞 원점으로 읽지 않고 현재 pen에서 같은 상대 상자를 쓴다.
    pub(crate) fn from_stored_tail_host(
        previous: &Paragraph,
        host: &Paragraph,
        next: &Paragraph,
        table: &Table,
        origin: f64,
        measured_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        if !single_flow_table(host)
            || host
                .text
                .chars()
                .any(|c| !c.is_whitespace() && !c.is_control() && c != '\u{FFFC}')
            || !is_para_topbottom_float(&table.common)
            || table.common.vert_align != VertAlign::Top
            || signed_hwpunit(table.common.vertical_offset) < 0
            || table.common.height == 0
            || table.common.height > i32::MAX as u32
            || table.outer_margin_top < 0
            || table.outer_margin_bottom < 0
            || host.line_segs.len() != 1
            || previous
                .controls
                .iter()
                .any(|control| !crate::renderer::composer::control_is_width_neutral_marker(control))
            || [previous, host, next].iter().any(|para| {
                para.stored_text_partition_is_dirty()
                    || para.cell_format_vpos_dirty
                    || para.line_segs.is_empty()
                    || para.line_segs.iter().any(|line| {
                        line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                            || line.line_height <= 0
                            || line.line_spacing < 0
                    })
            })
            || ![origin, measured_height, dpi]
                .iter()
                .all(|value| value.is_finite())
            || origin < 0.0
            || dpi <= 0.0
        {
            return None;
        }
        let caption = stored_vertical_caption_hu(table)?;
        let declared = i64::from(table.common.height) + caption;
        if (measured_height - declared as f64 * dpi / 7200.0).abs() > dpi / 7200.0 {
            return None;
        }
        let previous = previous.line_segs.last()?;
        let previous_end = i64::from(previous.vertical_pos)
            + i64::from(previous.line_height)
            + i64::from(previous.line_spacing);
        let offset = i64::from(signed_hwpunit(table.common.vertical_offset));
        let physical = offset
            + i64::from(table.outer_margin_top)
            + declared
            + i64::from(table.outer_margin_bottom);
        let line = &host.line_segs[0];
        let tail = i64::from(line.line_height) + i64::from(line.line_spacing);
        if i64::from(line.vertical_pos) - previous_end != physical
            || i64::from(next.line_segs[0].vertical_pos) - i64::from(line.vertical_pos) != tail
        {
            return None;
        }
        Some(Self {
            flow: ParagraphFloatFlow::Exclusion,
            anchor_y: origin,
            stored_host_origin: None,
            stored_successor_line_origin: Some(origin + (physical + tail) as f64 * dpi / 7200.0),
            table_left: None,
            table_top: origin + (offset + i64::from(table.outer_margin_top)) as f64 * dpi / 7200.0,
            occupied_bottom: origin + (physical + tail) as f64 * dpi / 7200.0,
        })
    }
}
