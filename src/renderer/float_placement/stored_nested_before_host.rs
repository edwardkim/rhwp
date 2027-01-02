//! 원본 호스트 줄 앞에 저장된 표 상자를 측정·배치에서 공유한다.

use super::{
    hwpunit_to_px, is_para_topbottom_float, signed_hwpunit, ParagraphFloatFlow,
    ParagraphFloatPlacement,
};
use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::shape::VertAlign;
use crate::model::table::{Cell, Table};
use crate::renderer::style_resolver::ResolvedStyleSet;

pub(super) fn original_lines(para: &Paragraph) -> bool {
    para.raw_break_type == 0 && original_line_metrics(para)
}

fn original_line_metrics(para: &Paragraph) -> bool {
    original_line_metrics_with(para, |line| line.line_spacing >= 0)
}

/// 음수 줄간격도 저장된 줄 전진이다. 줄 끝(`높이 + 줄간격`)이 줄 윗변 아래에 남는 줄만
/// 받아, 앞 문단의 저장 끝을 프레임 등식의 시작점으로 쓸 수 있게 한다.
/// [#9479] 02634 본문 상자 p[4]: lh 1100, ls −220 → 끝 12640 = 뒤 표 바깥 상자 시작.
fn original_lines_with_signed_spacing(para: &Paragraph) -> bool {
    para.raw_break_type == 0
        && original_line_metrics_with(para, |line| {
            line.line_height
                .checked_add(line.line_spacing)
                .is_some_and(|advance| advance > 0)
        })
}

/// 문단 안에서 쪽을 넘겨 되감긴 줄도 받는다. 줄이 원본이고 전진이 양수인지만 확인한다.
fn original_line_sources(para: &Paragraph) -> bool {
    para.raw_break_type == 0
        && original_line_boxes_with(para, |line| {
            line.line_height
                .checked_add(line.line_spacing)
                .is_some_and(|advance| advance > 0)
        })
}

fn original_line_boxes_with(para: &Paragraph, spacing: impl Fn(&LineSeg) -> bool) -> bool {
    !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && !para.line_segs.is_empty()
        && para.line_segs.iter().all(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && line.vertical_pos >= 0
                && line.line_height > 0
                && spacing(line)
        })
}

fn original_line_metrics_with(para: &Paragraph, spacing: impl Fn(&LineSeg) -> bool) -> bool {
    original_line_boxes_with(para, spacing)
        && para
            .line_segs
            .windows(2)
            .all(|pair| pair[1].vertical_pos >= pair[0].vertical_pos)
}

/// 선행 줄 끝과 호스트 줄 사이를 표의 실제 바깥 상자가 정확히 닫아야 한다.
/// 단순한 큰 vpos 점프는 근거가 아니다. 호스트 뒤 줄도 같은 저장 상자를 닫는다.
pub(crate) fn stored_nested_before_host_placement(
    cell: &Cell,
    para_index: usize,
    table: &Table,
    control_index: usize,
    origin: f64,
    table_height: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    if cell.dirty_flag {
        return None;
    }
    stored_table_before_host_frame(
        &cell.paragraphs,
        para_index,
        table,
        control_index,
        origin,
        table_height,
        styles,
        dpi,
    )
}

/// 셀의 마지막 저장 호스트는 뒤 문단 없이도 앞 줄 끝·표 상자로 인증한다.
/// 원본 호스트 줄의 점유 끝을 따로 발행해 표 높이로 그 공간을 대신하지 않는다.
fn terminal_table_before_host_frame(
    paragraphs: &[Paragraph],
    para_index: usize,
    table: &Table,
    control_index: usize,
    origin: f64,
    table_height: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    if para_index.checked_add(1)? != paragraphs.len() {
        return None;
    }
    table_before_closing_host_frame(
        paragraphs,
        para_index,
        table,
        control_index,
        origin,
        table_height,
        styles,
        dpi,
    )
}

/// [#8481] 쪽을 닫는 빈 host 도 뒤 문단 없이 앞 줄 끝·표 바깥 상자로 인증한다. 뒤 문단의 저장
/// 사다리가 host 줄 위로 되감겼으면(새 쪽·단의 시작) 그 줄은 이 프레임을 닫지 못하고, host 줄이
/// 프레임의 마지막 줄이다. 1613000-202500122 79쪽: 캡션 줄 끝 2200 + (바깥 위 141 + 표 41652 +
/// 바깥 아래 141) = host 줄 44134, 뒤 문단(쪽 나눔) 줄 1450; 한/글 Print 표 윗변 = 캡션 줄 끝 +
/// 바깥 위 141HU. 반환하는 `occupied_bottom` 은 host 줄 원점(표 바깥 상자 끝)이다.
pub(crate) fn stored_table_before_page_closing_host_frame(
    paragraphs: &[Paragraph],
    para_index: usize,
    table: &Table,
    control_index: usize,
    origin: f64,
    table_height: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    let [host] = paragraphs.get(para_index)?.line_segs.as_slice() else {
        return None;
    };
    let next = paragraphs.get(para_index.checked_add(1)?)?;
    let rewound = original_line_metrics(next)
        && next
            .line_segs
            .first()
            .is_some_and(|line| line.vertical_pos < host.vertical_pos);
    if !rewound || para_index == 0 {
        return None;
    }
    let mut placement = table_before_closing_host_frame(
        paragraphs,
        para_index,
        table,
        control_index,
        origin,
        table_height,
        styles,
        dpi,
    )?;
    placement.occupied_bottom = placement.stored_host_origin?;
    Some(placement)
}

fn table_before_closing_host_frame(
    paragraphs: &[Paragraph],
    para_index: usize,
    table: &Table,
    control_index: usize,
    origin: f64,
    table_height: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    let para = paragraphs.get(para_index)?;
    // [#8677] 셀의 유일한 문단이면 앞 줄 대신 셀 내용 위(0)가 표 바깥 상자의 시작이다
    // (docs#762 89쪽: 표만 담은 셀 문단, 호스트 줄 vpos 26096 = 표 바깥 상자 끝).
    let previous = para_index
        .checked_sub(1)
        .map(|index| paragraphs.get(index))
        .unwrap_or(None);
    if para_index != 0 && previous.is_none() {
        return None;
    }
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    if ![dpi, origin, table_height]
        .iter()
        .all(|value| value.is_finite())
        || dpi <= 0.0
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
        || table.caption.is_some()
        || !is_para_topbottom_float(&table.common)
        || !table.common.flow_with_text
        || table.common.vert_align != crate::model::shape::VertAlign::Top
        || signed_hwpunit(table.common.vertical_offset) < 0
        || table.outer_margin_top < 0
        || table.outer_margin_bottom < 0
        || !para.text.trim().is_empty()
        || control_index != 0
        || !matches!(para.controls.as_slice(), [Control::Table(_)])
        || previous.is_some_and(|previous| !previous.controls.is_empty())
        || !original_lines(para)
        || previous.is_some_and(|previous| !original_lines(previous))
    {
        return None;
    }
    let style = styles.para_styles.get(para.para_shape_id as usize)?;
    let offset = hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi);
    let top = hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
    let bottom = hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
    let outer = offset + top + table_height + bottom;
    let preceding = match previous {
        Some(previous) => {
            let last = previous.line_segs.last()?;
            let previous_style = styles.para_styles.get(previous.para_shape_id as usize)?;
            hwpunit_to_px(
                last.vertical_pos
                    .checked_add(last.line_height)?
                    .checked_add(last.line_spacing)?,
                dpi,
            ) + previous_style.spacing_after
        }
        None => 0.0,
    } + style.spacing_before;
    let epsilon = hwpunit_to_px(2, dpi);
    if (table_height - hwpunit_to_px(table.common.height as i32, dpi)).abs() > epsilon
        || (preceding + outer - hwpunit_to_px(host.vertical_pos, dpi)).abs() > epsilon
    {
        return None;
    }
    let host_origin = origin + style.spacing_before;
    let anchor_y = host_origin - outer;
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y,
        stored_host_origin: Some(host_origin),
        stored_successor_line_origin: None,
        table_left: None,
        table_top: anchor_y + offset + top,
        // 셀의 마지막 문단 뒤 간격은 일반 셀 유닛과 동일하게 점유하지 않는다.
        occupied_bottom: host_origin + hwpunit_to_px(host.line_height, dpi),
    })
}

/// 측정도 같은 저장 앞·뒤 줄과 표 바깥 상자로 호스트의 줄 소속을 확인한다.
/// 셀 편집 여부는 셀을 소유한 호출자가, 저장 줄의 유효성은 이 함수가 확인한다.
/// `table_height` 는 캡션과 그 간격까지 잰 상자다. 위쪽 캡션은 바깥 위 여백과 표 본체 사이를
/// 차지하므로 저장 캡션 줄 높이를 떼어 글 있는 호스트와 같은 등식에 넣는다(문서 이슈 #890
/// 106쪽: 앞 끝 23037 + 283 + 캡션 1850 + 표 4961 + 283 = 호스트 줄 30414).
pub(crate) fn stored_table_before_host_frame(
    paragraphs: &[Paragraph],
    para_index: usize,
    table: &Table,
    control_index: usize,
    origin: f64,
    table_height: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    let caption_extent = match table.caption.as_ref() {
        Some(caption) if caption.direction == crate::model::shape::CaptionDirection::Top => {
            hwpunit_to_px(
                i32::try_from(super::stored_empty_host_frame::stored_vertical_caption_hu(
                    table,
                )?)
                .ok()?,
                dpi,
            )
        }
        _ => 0.0,
    };
    // 마지막 호스트도 같은 닫힌 상자의 소유자다. 측정의 블록 흐름과 실제
    // 배치가 서로 다른 프레임 수용 조건을 사용하지 않도록 여기서 선택한다.
    stored_table_between_host_frames(
        paragraphs,
        para_index,
        table,
        control_index,
        origin,
        table_height - caption_extent,
        caption_extent,
        styles,
        dpi,
        false,
    )
    .or_else(|| {
        terminal_table_before_host_frame(
            paragraphs,
            para_index,
            table,
            control_index,
            origin,
            table_height,
            styles,
            dpi,
        )
    })
}

/// 글 있는 호스트 줄 앞에 저장된 표는 앞뒤 줄이 바깥 상자를 닫을 때만 같은 흐름을 쓴다. 칸의 첫
/// 문단이면 앞 줄 대신 칸 내용 위(0)가 표 바깥 상자의 시작이다(문서 이슈 #1172 10쪽: 바깥 위
/// 141 + 표 8720 + 바깥 아래 141 = 글줄 9002, 글줄 끝 10322 = 다음 문단).
/// 위쪽 캡션은 바깥 위 여백과 표 본체 사이를 차지하므로 `caption_extent`(캡션 + 간격)로
/// 같은 상자에 넣는다. 반환하는 `table_top` 은 캡션을 포함한 상자의 위끝이다.
pub(crate) fn stored_visible_table_before_host_frame(
    cell: &Cell,
    para_index: usize,
    table: &Table,
    table_height: f64,
    caption_extent: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    if cell.dirty_flag {
        return None;
    }
    stored_table_between_host_frames(
        &cell.paragraphs,
        para_index,
        table,
        0,
        0.0,
        table_height,
        caption_extent,
        styles,
        dpi,
        true,
    )
}

/// [#8560] 뒤 문단이 글자 없는 문단 기준 자리차지 표 하나의 host 여도 그 저장 줄은 뒤 문단의
/// 시작이다 — 아래 등식(`host 줄 끝 = 뒤 저장 줄`)이 이 host 줄의 종료 진행량을 증명한다. 뒤
/// host 줄이 자기 표 띠 아래로 밀려 저장됐으면 그 vpos 는 뒤 문단 원점 + 띠라 등식이 깨지므로
/// 따로 거를 필요가 없다. 안건표지 별지(21138757) 1쪽: 문단 0.8 줄 35780 + 1100 + 660 = 문단
/// 0.9 줄 37540, 한/글 Print 의 0.9 표 윗변 = 37540 + 오프셋 1685 + 바깥 위 284 HU.
fn next_textless_para_float_host(next: &Paragraph, next_table: &Table) -> bool {
    !next_table.common.treat_as_char
        && is_para_topbottom_float(&next_table.common)
        && next.text.trim().is_empty()
}

/// 글자 없이 자리차지 표와 글자처럼 취급한 그림만 차례로 든 문단. 그림이 든 줄은 글줄과 같이
/// 표 바깥 상자 아래에 저장된다(07148 문단 123 안쪽 문단 2: 앞 줄 끝 3250 + 표 141 + 2750 + 141
/// = 그림 줄 6282, 줄 끝 7932 = 다음 문단).
pub(crate) fn inline_pictures_follow_table(para: &Paragraph) -> bool {
    let Some((Control::Table(table), rest)) = para.controls.split_first() else {
        return false;
    };
    para.text.is_empty()
        && para.line_segs.len() == 1
        && !rest.is_empty()
        && is_para_topbottom_float(&table.common)
        && rest.iter().all(
            |control| matches!(control, Control::Picture(picture) if picture.common.treat_as_char),
        )
}

fn stored_table_between_host_frames(
    paragraphs: &[Paragraph],
    para_index: usize,
    table: &Table,
    control_index: usize,
    origin: f64,
    table_height: f64,
    caption_extent: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
    visible_host: bool,
) -> Option<ParagraphFloatPlacement> {
    let para = paragraphs.get(para_index)?;
    let previous = para_index
        .checked_sub(1)
        .and_then(|index| paragraphs.get(index));
    if previous.is_none() && !visible_host {
        return None;
    }
    let next = paragraphs.get(para_index.checked_add(1)?)?;
    // 글 있는 host 는 표 아래로 밀린 여러 줄을 가질 수 있다. 표 상자는 첫 줄 앞을, 다음 문단은
    // 마지막 줄 뒤를 닫는다(07362 486쪽 칸 p[26]: 앞 끝 2564 + 283 + 5078 + 283 = 첫 줄 8208,
    // 둘째 줄 9490 + 950 + 332 = 다음 문단 10772).
    let (host, host_last) = match para.line_segs.as_slice() {
        [host] => (host, host),
        [host, .., last] if visible_host => (host, last),
        _ => return None,
    };
    let picture_line = visible_host && inline_pictures_follow_table(para);
    let only_inline_pictures = |para: &Paragraph| {
        para.controls.iter().all(
            |control| matches!(control, Control::Picture(picture) if picture.common.treat_as_char),
        )
    };
    if !dpi.is_finite()
        || dpi <= 0.0
        || !origin.is_finite()
        || !table_height.is_finite()
        || table.common.height > i32::MAX as u32
        || !caption_extent.is_finite()
        || caption_extent < 0.0
        || table.caption.as_ref().is_some_and(|caption| {
            caption.direction != crate::model::shape::CaptionDirection::Top
        })
        || !is_para_topbottom_float(&table.common)
        || !table.common.flow_with_text
        || (table.common.vertical_offset as i32) < 0
        || (!visible_host && !para.text.trim().is_empty())
        || (visible_host
            && ((!picture_line
                && (!para
                    .text
                    .chars()
                    .any(|ch| !ch.is_whitespace() && !ch.is_control())
                    || para.char_offsets.is_empty()))
                // 줄이 하나면 앵커가 글자 뒤에 있어도 표는 문단 위에서 자리를 잡는다. 표가 그
                // 줄 앞에 있다는 근거는 아래 등식이다.
                || (para.line_segs.len() > 1
                    && para.control_text_positions().first().copied() != Some(0))
                || table.common.vert_align != VertAlign::Top
                || table.outer_margin_top < 0
                || table.outer_margin_bottom < 0))
        || control_index != 0
        || !(picture_line || matches!(para.controls.as_slice(), [Control::Table(_)]))
        // 글자처럼 취급한 그림은 제 줄 안에 있어 앞 문단의 저장 줄 끝을 바꾸지 않는다.
        || previous.is_some_and(|previous| {
            !(previous.controls.is_empty() || picture_line && only_inline_pictures(previous))
        })
        || !(next.controls.is_empty()
            || (next.line_segs.len() == 1
                && match next.controls.as_slice() {
                    [Control::Table(next_table)] => {
                        crate::renderer::composer::stored_first_tac_line(next).is_some()
                            || (next_textless_para_float_host(next, next_table)
                                && (!visible_host
                                    || (next_table.common.flow_with_text
                                        && next_table.common.vert_align == VertAlign::Top
                                        && next_table.common.vertical_offset == 0
                                        && next
                                            .line_segs
                                            .first()
                                            .is_some_and(|line| line.segment_width == 0))))
                    }
                    _ => false,
                }))
        || !original_lines(para)
        || previous.is_some_and(|previous| !original_lines_with_signed_spacing(previous))
        || !original_lines(next)
    {
        return None;
    }
    // 전체 셀 좌표를 되감은 뒤의 줄은 앞 프레임의 표 원점을 복원하지 않는다.
    let prefix: Vec<_> = paragraphs[..=para_index]
        .iter()
        .flat_map(|paragraph| &paragraph.line_segs)
        .collect();
    // 셀 첫 줄의 단일 단 선언은 저장 좌표를 되감지 않는다.
    let original_prefix = paragraphs[..=para_index]
        .iter()
        .enumerate()
        .all(|(index, paragraph)| {
            original_lines(paragraph)
                // host 앞 문단들의 음수 줄간격은 아래 단조 vpos 검사가 받치는 저장 전진이다.
                || (index < para_index && original_lines_with_signed_spacing(paragraph))
                // 앞 문단보다 먼저 쪽을 넘긴 문단은 그 안에서 되감긴다. 이 표의 앞뒤 줄은 모두
                // 되감긴 뒤의 축에 있으므로 줄의 출처만 확인한다.
                || (index + 1 < para_index && original_line_sources(paragraph))
                || (visible_host
                    && index == 0
                    && paragraph.raw_break_type == 0x02
                    && matches!(paragraph.controls.as_slice(), [Control::ColumnDef(columns)]
                        if columns.column_count == 1)
                    && paragraph
                        .line_segs
                        .first()
                        .is_some_and(|line| line.vertical_pos == 0)
                    && original_line_metrics(paragraph))
        });
    // 앞 문단보다 먼저 되감긴 좌표(쪽을 넘어 이어진 칸의 새 사다리)는 이 표의 앞뒤 줄과 같은
    // 축 안에 있다. 앞 문단·host 사이에서 되감기면 앞 프레임의 원점이라 거른다.
    let previous_start = prefix.len()
        - para.line_segs.len()
        - previous.map_or(0, |previous| previous.line_segs.len());
    if !original_prefix
        || prefix.windows(2).enumerate().any(|(index, pair)| {
            pair[1].vertical_pos < pair[0].vertical_pos && index + 1 > previous_start
        })
    {
        return None;
    }
    let style = styles.para_styles.get(para.para_shape_id as usize)?;
    let next_style = styles.para_styles.get(next.para_shape_id as usize)?;
    if visible_host && (style.spacing_before != 0.0 || style.spacing_after != 0.0) {
        return None;
    }
    let declared = hwpunit_to_px(table.common.height as i32, dpi);
    let epsilon = hwpunit_to_px(2, dpi);
    let lead = hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
    let tail = hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
    let offset = hwpunit_to_px(table.common.vertical_offset as i32, dpi);
    let outer = offset + lead + caption_extent + table_height + tail;
    let previous_end = match previous {
        Some(previous) => {
            let line = previous.line_segs.last()?;
            let previous_style = styles.para_styles.get(previous.para_shape_id as usize)?;
            hwpunit_to_px(
                line.vertical_pos
                    .checked_add(line.line_height)?
                    .checked_add(line.line_spacing)?,
                dpi,
            ) + previous_style.spacing_after
        }
        None => 0.0,
    } + style.spacing_before;
    let source_host = hwpunit_to_px(host.vertical_pos, dpi);
    let host_end = hwpunit_to_px(host_last.vertical_pos, dpi)
        + hwpunit_to_px(
            host_last.line_height.checked_add(host_last.line_spacing)?,
            dpi,
        )
        + style.spacing_after
        + next_style.spacing_before;
    // 다음 문단이 새 쪽의 저장 프레임을 열면 호스트 줄 끝과 같은 축에 있지 않다. 이때는
    // 앞 문단 끝 + 표 바깥 상자 = 첫 줄 등식만으로 표가 줄 앞에 있음을 확인한다(문서 이슈 #668
    // 250쪽: 12888 + 오프셋 154 + 141 + 7128 + 141 = 20452, 다음 문단 0).
    let next_start = next.line_segs.first()?.vertical_pos;
    let next_opens_stored_frame =
        visible_host && previous.is_some() && next_start == 0 && host_last.vertical_pos > 0;
    if (table_height - declared).abs() > epsilon
        || (previous_end + outer - source_host).abs() > epsilon
        || (!next_opens_stored_frame && (host_end - hwpunit_to_px(next_start, dpi)).abs() > epsilon)
    {
        return None;
    }
    let host_origin = origin + style.spacing_before;
    let anchor_y = host_origin - outer;
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y,
        stored_host_origin: visible_host.then_some(host_origin),
        stored_successor_line_origin: None,
        table_left: None,
        table_top: anchor_y + offset + lead,
        occupied_bottom: host_origin,
    })
}

/// 단을 여는 표의 끝과 첫 호스트 줄·다음 줄이 원본 단 축을 닫는다.
/// 첫 줄의 절대 vpos만으로 축을 만들지 않고 측정한 표 상자도 대조한다.
/// 위쪽 캡션은 바깥 위 여백과 표 본체 사이를 차지한다. `table_height` 는 캡션과 그 간격을 포함한
/// 상자이며, 반환하는 `table_top` 도 캡션 위끝이다(문서 이슈 #867 76쪽:
/// 바깥 위 141 + 캡션 1950 + 표 52578 + 바깥 아래 141 = 글줄 54810, 글줄 끝 56462 = 다음 문단).
#[allow(clippy::too_many_arguments)]
pub(crate) fn stored_opening_table_before_host_frame(
    para: &Paragraph,
    next: &Paragraph,
    table: &Table,
    control_index: usize,
    table_height: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    let after = next.line_segs.first()?;
    if !dpi.is_finite()
        || dpi <= 0.0
        || !table_height.is_finite()
        || !is_para_topbottom_float(&table.common)
        || !table.common.flow_with_text
        || table.common.treat_as_char
        || table.caption.as_ref().is_some_and(|caption| {
            caption.direction != crate::model::shape::CaptionDirection::Top
        })
        || table.common.vert_align != crate::model::shape::VertAlign::Top
        || signed_hwpunit(table.common.vertical_offset) < 0
        || table.common.height > i32::MAX as u32
        || !para
            .text
            .chars()
            .any(|ch| !ch.is_whitespace() && !ch.is_control())
        || para.control_text_positions().get(control_index).copied() != Some(0)
        // 구역·다단 정의는 새 단의 메타데이터다. 쪽/단 강제 나눔과
        // 구별하며, 호출자가 확인한 빈 단의 원본 프레임을 보존한다.
        || para.raw_break_type & !0x03 != 0
        || !matches!(
            para.column_type,
            crate::model::paragraph::ColumnBreakType::None
                | crate::model::paragraph::ColumnBreakType::Section
                | crate::model::paragraph::ColumnBreakType::MultiColumn
        )
        || !original_line_metrics(para)
        || !original_lines(next)
        || para.cell_format_vpos_dirty
        || next.cell_format_vpos_dirty
        || !next.controls.is_empty()
    {
        return None;
    }
    if para.controls.iter().enumerate().any(|(index, control)| {
        index != control_index
            && !matches!(
                control,
                Control::SectionDef(_)
                    | Control::ColumnDef(_)
                    | Control::PageNumberPos(_)
                    | Control::Header(_)
                    | Control::Footer(_)
            )
    }) {
        return None;
    }
    let top = hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi)
        + hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
    let bottom = top + table_height + hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
    let source_host = hwpunit_to_px(host.vertical_pos, dpi);
    // 캡션이 있으면 측정 상자는 선언 높이보다 크고, 그 크기는 아래 저장 줄 등식이 확인한다.
    let caption_extent = table_height - hwpunit_to_px(table.common.height as i32, dpi);
    let caption_mismatch = if table.caption.is_some() {
        caption_extent <= 0.0
    } else {
        caption_extent.abs() > hwpunit_to_px(1, dpi)
    };
    if caption_mismatch
        || (source_host - bottom).abs() > hwpunit_to_px(1, dpi)
        || host.line_height <= 0
        || host.line_spacing < 0
        || host
            .vertical_pos
            .checked_add(host.line_height)?
            .checked_add(host.line_spacing)?
            != after.vertical_pos
    {
        return None;
    }
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y: 0.0,
        stored_host_origin: Some(source_host),
        stored_successor_line_origin: None,
        table_left: None,
        table_top: top,
        occupied_bottom: bottom,
    })
}

/// 새 쪽을 여는 글 없는 호스트의 자리차지 표도 표 바깥 상자 바로 아래에 호스트 줄을 저장한다.
/// 쪽 영역에 묶인 표는 음수 오프셋이어도 본문 위끝에서 시작한다(문서 이슈 #800 68쪽:
/// 오프셋 −12400, 표 9525 = 호스트 줄 9525, 줄 끝 14645 + 다음 문단 앞 간격 1000 = 15645).
pub(crate) fn stored_opening_table_before_blank_host_frame(
    para: &Paragraph,
    next: &Paragraph,
    table: &Table,
    control_index: usize,
    table_height: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    if !dpi.is_finite()
        || dpi <= 0.0
        || !table_height.is_finite()
        || !para.text.trim().is_empty()
        || !is_para_topbottom_float(&table.common)
        || !table.common.flow_with_text
        || table.caption.is_some()
        || table.common.vert_align != VertAlign::Top
        || table.common.height > i32::MAX as u32
        || table.outer_margin_top < 0
        || table.outer_margin_bottom < 0
        || para.column_type != crate::model::paragraph::ColumnBreakType::Page
        || !original_line_metrics(para)
        || !original_lines(next)
        || !next.controls.is_empty()
        || para.controls.iter().enumerate().any(|(index, control)| {
            index != control_index
                && !matches!(
                    control,
                    Control::PageNumberPos(_) | Control::Header(_) | Control::Footer(_)
                )
        })
    {
        return None;
    }
    let style = styles.para_styles.get(para.para_shape_id as usize)?;
    let next_style = styles.para_styles.get(next.para_shape_id as usize)?;
    let epsilon = hwpunit_to_px(2, dpi);
    let top = hwpunit_to_px(signed_hwpunit(table.common.vertical_offset).max(0), dpi)
        + hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
    let bottom = top + table_height + hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
    let host_end = hwpunit_to_px(
        host.vertical_pos
            .checked_add(host.line_height)?
            .checked_add(host.line_spacing)?,
        dpi,
    ) + style.spacing_after
        + next_style.spacing_before;
    let next_line = hwpunit_to_px(next.line_segs.first()?.vertical_pos, dpi);
    if (table_height - hwpunit_to_px(table.common.height as i32, dpi)).abs() > epsilon
        || (hwpunit_to_px(host.vertical_pos, dpi) - bottom).abs() > epsilon
        || (host_end - next_line).abs() > epsilon
    {
        return None;
    }
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y: 0.0,
        stored_host_origin: Some(bottom),
        stored_successor_line_origin: None,
        table_left: None,
        table_top: top,
        occupied_bottom: bottom,
    })
}
