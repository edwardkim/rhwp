//! 저장 빈 문단의 전체 전진과 실제 줄 상자 뒤 간격을 함께 생산한다.

use super::{hwpunit_to_px, Control, Paragraph, VertAlign, VertRelTo};

pub(crate) struct StoredEmptySuccessorGeometry {
    pub(crate) advance: f64,
    pub(crate) trailing: f64,
    pub(crate) owns_reduced_line_box: bool,
}

/// 기존 측정·배치는 같은 공통 결과의 전체 전진을 소비한다.
pub(crate) fn stored_empty_successor_advance(
    paragraphs: &[Paragraph],
    index: usize,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    stored_empty_successor_geometry(paragraphs, index, styles, dpi).map(|geometry| geometry.advance)
}

/// The next saved origin includes the empty line's actual advance and bands.
/// A coincident empty origin is accepted only when the following text stream
/// independently continues from that same origin; local zero resets do not.
pub(crate) fn stored_empty_successor_geometry(
    paragraphs: &[Paragraph],
    index: usize,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<StoredEmptySuccessorGeometry> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let current = paragraphs.get(index)?;
    let next = paragraphs.get(index + 1)?;
    let [line] = current.line_segs.as_slice() else {
        return None;
    };
    let next_line = next.line_segs.first()?;
    let natural = |p: &Paragraph| {
        !p.stored_text_partition_is_dirty()
            && !p.cell_format_vpos_dirty
            && p.column_type == ColumnBreakType::None
            && !p.line_segs.is_empty()
            && p.line_segs.iter().all(|s| {
                s.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    && s.vertical_pos >= 0
                    && s.line_height > 0
            })
    };
    if !natural(current)
        || !natural(next)
        || next.line_segs.iter().any(|s| s.line_spacing < 0)
        || !current.controls.is_empty()
        || !current.text.trim().is_empty()
    {
        return None;
    }
    let delta = next_line.vertical_pos.checked_sub(line.vertical_pos)?;
    if delta < 0 {
        return None;
    }
    // Repeated local zero origins do not certify a shared cell coordinate
    // frame. In particular, a later positive origin cannot be turned into
    // an enormous empty-line advance after such a coincident restart.
    // A positive-to-zero page restart and the independently authenticated
    // coincident empty/text slot below retain their separate contracts.
    if delta > 0 && line.vertical_pos == 0 {
        if let Some(previous) = index.checked_sub(1).and_then(|i| paragraphs.get(i)) {
            if previous.line_segs.last().is_some_and(|last| {
                last.vertical_pos == 0 && last.line_height > 0 && last.line_spacing >= 0
            }) {
                return None;
            }
        }
    }
    if delta == 0 {
        let last = next.line_segs.last()?;
        let following = paragraphs.get(index + 2)?;
        let following_line = following.line_segs.first()?;
        if next.text.trim().is_empty()
            || !next.controls.is_empty()
            || !natural(following)
            || following.line_segs.iter().any(|s| s.line_spacing < 0)
            || !following.controls.is_empty()
            || following_line.vertical_pos
                != last
                    .vertical_pos
                    .checked_add(last.line_height)?
                    .checked_add(last.line_spacing)?
        {
            return None;
        }
    }
    let before = styles
        .para_styles
        .get(next.para_shape_id as usize)?
        .spacing_before;
    let after = styles
        .para_styles
        .get(current.para_shape_id as usize)
        .map_or(0.0, |style| style.spacing_after);
    let plain_advance = line
        .line_height
        .checked_add(line.line_spacing)
        .and_then(|height| height.checked_add(crate::renderer::px_to_hwpunit(after + before, dpi)));
    // 음수 줄간격이 있는 실제 빈 줄은 높이보다 짧게 전진할 수 있다.
    // 연속된 본문 두 줄의 저장 원점이 그 짧은 슬롯의 양쪽을 닫을 때만
    // 빈 오버레이와 구분한다. 별도 쪽/단 경계나 개체 띠는 제외한다.
    let owns_reduced_line_box = line.line_spacing < 0;
    if owns_reduced_line_box {
        let previous = paragraphs.get(index.checked_sub(1)?)?;
        let previous_line = previous.line_segs.last()?;
        let incoming_spacing = styles
            .para_styles
            .get(previous.para_shape_id as usize)?
            .spacing_after
            + styles
                .para_styles
                .get(current.para_shape_id as usize)?
                .spacing_before;
        let incoming = previous_line
            .vertical_pos
            .checked_add(previous_line.line_height)?
            .checked_add(previous_line.line_spacing)?
            .checked_add(crate::renderer::px_to_hwpunit(incoming_spacing, dpi))?;
        if !natural(previous)
            || !previous.controls.is_empty()
            || previous.text.trim().is_empty()
            || !next.controls.is_empty()
            || next.text.trim().is_empty()
            || line.is_first_line_of_page()
            || line.is_first_line_of_column()
            || next_line.is_first_line_of_page()
            || next_line.is_first_line_of_column()
            || line.vertical_pos <= previous_line.vertical_pos
            || delta <= 0
            || line.line_height.checked_add(line.line_spacing)? <= 0
            || incoming != line.vertical_pos
            || plain_advance != Some(delta)
        {
            return None;
        }
    }
    let text_precedes_table = matches!(next.controls.as_slice(), [Control::Table(_)])
        && next.line_segs.get(1).is_some_and(|second| {
            let end = next.line_seg_text_start_of(second.text_start);
            next.text
                .chars()
                .zip(&next.char_offsets)
                .any(|(ch, &offset)| {
                    offset < end && !ch.is_whitespace() && !ch.is_control() && ch != '\u{FFFC}'
                })
        })
        && crate::renderer::composer::control_slot_line_index(next, 0)
            .is_some_and(|owner| owner > 0);
    // 뒤 문단의 첫 줄이 실제 본문이고 중첩 표가 후속 줄에 있을 때도,
    // 빈 줄과 문단 간격이 저장 원점을 정확히 닫으면 일반 줄 전진이다.
    if !next.controls.is_empty()
        && !(text_precedes_table && plain_advance == Some(delta))
        && !matches!(next.controls.as_slice(), [Control::Table(t)]
        if !t.common.treat_as_char && t.common.vert_rel_to == VertRelTo::Para
            && t.common.vert_align == VertAlign::Top && t.common.vertical_offset == 0
            && next.text.trim().is_empty())
    {
        return None;
    }
    // 다음 문단이 빈 자리차지 표 호스트이고 저장 호스트 줄이 이 줄 끝 + 표 바깥
    // 상자에 정확히 놓였으면, 그 띠는 호스트 표가 소유한다. 빈 줄이 띠까지 전진하면
    // 호스트 표의 행 유닛과 이중으로 계상된다(docs#715 9쪽 조직도: 377px + 353px).
    let band = host_table_band_after(line, next, next_line, current, styles, dpi).unwrap_or(0);
    let advance = hwpunit_to_px(delta.checked_sub(band)?, dpi) - before;
    // 저장 차이는 현재 줄의 상단부터 시작하지만 소비자는 문단 앞 간격을
    // 적용하기 전 커서를 넘긴다. 뒤 문단의 앞 간격은 그 배치에서 소비하므로
    // 제외하고, 현재 문단의 흐름 앞 간격은 측정과 같이 한 번 포함한다.
    // #8480 첫 빈 문단도 저장 원점부터 다음 원점까지의 차이에는 첫 앞 띠가
    // 들어 있지 않다. 측정과 배치가 모두 앞 간격 적용 전의 커서에서 시작한다.
    let current_before = crate::renderer::cell_paragraph_spacing::paragraph_before(
        current,
        index,
        styles
            .para_styles
            .get(current.para_shape_id as usize)
            .map_or(0.0, |style| style.spacing_before),
        dpi,
    )
    .occupied_before();
    // 원본 전진이 실제 한 글줄과 명시적인 간격으로 설명될 때만
    // 뒤 간격을 분리한다. 동시 원점·별도 예약 띠를 잉크 높이로 추정하지 않는다.
    let trailing = if plain_advance == Some(delta) {
        (hwpunit_to_px(line.line_spacing, dpi) + after).max(0.0)
    } else {
        0.0
    };
    (advance >= 0.0).then_some(StoredEmptySuccessorGeometry {
        advance: current_before + advance,
        trailing,
        owns_reduced_line_box,
    })
}

/// 빈 줄 끝과 다음 빈 호스트 줄 사이를 그 호스트의 문단 기준 자리차지 표 바깥 상자가
/// 정확히 닫으면 그 상자 높이(HWPUNIT)를 돌려준다. 줄 끝·문단 간격·바깥 여백을 모두
/// 저장값으로 대조하며 2HU 를 넘는 어긋남은 띠의 근거로 쓰지 않는다.
fn host_table_band_after(
    line: &crate::model::paragraph::LineSeg,
    next: &Paragraph,
    next_line: &crate::model::paragraph::LineSeg,
    current: &Paragraph,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let [Control::Table(table)] = next.controls.as_slice() else {
        return None;
    };
    if table.caption.is_some() || table.common.height > i32::MAX as u32 {
        return None;
    }
    let after = styles
        .para_styles
        .get(current.para_shape_id as usize)
        .map_or(0.0, |style| style.spacing_after);
    let before = styles
        .para_styles
        .get(next.para_shape_id as usize)
        .map_or(0.0, |style| style.spacing_before);
    let band = i32::from(table.outer_margin_top)
        .checked_add(table.common.height as i32)?
        .checked_add(i32::from(table.outer_margin_bottom))?;
    let line_end = line
        .vertical_pos
        .checked_add(line.line_height)?
        .checked_add(line.line_spacing)?;
    let host = line_end
        .checked_add(crate::renderer::px_to_hwpunit(after + before, dpi))?
        .checked_add(band)?;
    (host.abs_diff(next_line.vertical_pos) <= 2).then_some(band)
}

/// 앞 줄 끝 + 표 바깥 상자 = 빈 호스트 줄, 호스트 줄 + 줄 전진 = 뒤 문단 줄이 모두
/// 저장값으로 닫히면 표 뒤의 호스트 줄은 자기 줄 상자를 소유한다(HWPUNIT 전진량).
/// 같은 축의 세 줄만 대조하므로 그보다 앞선 쪽 프레임 되감김과 무관하다.
pub(crate) fn stored_empty_host_line_after_band(
    paragraphs: &[Paragraph],
    host_index: usize,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    let previous = paragraphs.get(host_index.checked_sub(1)?)?;
    let host = paragraphs.get(host_index)?;
    let next = paragraphs.get(host_index + 1)?;
    let [host_line] = host.line_segs.as_slice() else {
        return None;
    };
    let previous_line = previous.line_segs.last()?;
    let next_line = next.line_segs.first()?;
    let original = |line: &LineSeg| {
        line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && line.vertical_pos >= 0
            && line.line_height > 0
            && line.line_spacing >= 0
    };
    if !host.text.trim().is_empty()
        || !previous.controls.is_empty()
        || [previous, host, next]
            .iter()
            .any(|p| p.stored_text_partition_is_dirty() || p.cell_format_vpos_dirty)
        || !original(previous_line)
        || !original(host_line)
        || !original(next_line)
    {
        return None;
    }
    let [Control::Table(table)] = host.controls.as_slice() else {
        return None;
    };
    if table.common.treat_as_char
        || table.common.vert_rel_to != VertRelTo::Para
        || table.common.vert_align != VertAlign::Top
        || table.common.vertical_offset != 0
    {
        return None;
    }
    host_table_band_after(previous_line, host, host_line, previous, styles, dpi)?;
    let advance = host_line.line_height.checked_add(host_line.line_spacing)?;
    let after = styles
        .para_styles
        .get(host.para_shape_id as usize)
        .map_or(0.0, |style| style.spacing_after);
    let before = styles
        .para_styles
        .get(next.para_shape_id as usize)
        .map_or(0.0, |style| style.spacing_before);
    let expected = host_line
        .vertical_pos
        .checked_add(advance)?
        .checked_add(crate::renderer::px_to_hwpunit(after + before, dpi))?;
    (expected.abs_diff(next_line.vertical_pos) <= 2).then_some(advance)
}

/// 빈 호스트의 저장 줄과 뒤 문단의 저장 첫 줄이 모두 자리차지 표 위에 들어가는가.
///
/// 한/글은 세로 오프셋이 자기 줄 높이 이상인 표를 줄 아래에 놓고 줄을 밀지 않는다. 뒤 문단도
/// 표 위끝까지 남은 자리에 들어가면 호스트 줄 바로 다음에서 시작한다(156666489 문단 18·19:
/// 호스트 줄 9600+300+180 = 10080 = 뒤 줄, 뒤 줄 끝 11380 ≤ 표 위끝 9600+1944 = 11544).
/// 표 높이는 흐름이 아니라 뒤 글줄이 피할 띠로 남는다.
pub(crate) fn stored_lines_fit_above_empty_host_table(
    host: &Paragraph,
    next: &Paragraph,
    table: &crate::model::table::Table,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> bool {
    use crate::model::paragraph::LineSeg;
    let ([host_line], [Control::Table(_)]) = (host.line_segs.as_slice(), host.controls.as_slice())
    else {
        return false;
    };
    let Some(next_line) = next.line_segs.first() else {
        return false;
    };
    let original = |line: &LineSeg| {
        line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && line.vertical_pos >= 0
            && line.line_height > 0
            && line.line_spacing >= 0
    };
    if !host.text.is_empty()
        || !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        || table.common.vert_align != VertAlign::Top
        || table.caption.is_some()
        || [host, next]
            .iter()
            .any(|p| p.stored_text_partition_is_dirty() || p.cell_format_vpos_dirty)
        || !original(host_line)
        || !original(next_line)
    {
        return false;
    }
    let spacing =
        |para: &Paragraph, pick: fn(&crate::renderer::style_resolver::ResolvedParaStyle) -> f64| {
            styles
                .para_styles
                .get(para.para_shape_id as usize)
                .map_or(0.0, pick)
        };
    let between = crate::renderer::px_to_hwpunit(
        spacing(host, |style| style.spacing_after) + spacing(next, |style| style.spacing_before),
        dpi,
    );
    let offset = i64::from(crate::renderer::float_placement::signed_hwpunit(
        table.common.vertical_offset,
    ));
    let band_top = i64::from(host_line.vertical_pos) + offset;
    let host_end = i64::from(host_line.vertical_pos)
        + i64::from(host_line.line_height)
        + i64::from(host_line.line_spacing)
        + i64::from(between);
    offset >= i64::from(host_line.line_height)
        && (host_end - i64::from(next_line.vertical_pos)).abs() <= 2
        && i64::from(next_line.vertical_pos) + i64::from(next_line.line_height) <= band_top
}
