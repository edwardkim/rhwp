//! 저장 줄 사다리의 간격·프레임 소유 유효성 판정.
//!
//! 문단·스타일과 실제 수용한 앞뒤 프레임을 읽어 판정을 반환한다.
//! 실제 spacing 트림과 dirty 전환·페이지 전진은 호출자가 수행한다.

use crate::model::paragraph::Paragraph;

/// 실제 현재 흐름에서 이미 무효가 된 자동 저장 경계를 조기 흡수도 공유한다.
pub(in crate::renderer::typeset) fn stored_page_boundary_invalidated_at_current_flow(
    st: &super::super::TypesetState,
    paragraphs: &[Paragraph],
    index: usize,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
) -> bool {
    stored_frame_prefix_consumed_before_page(st, paragraphs, index, styles)
        || stored_page_boundary_invalidated_by_reflow(
            st.profile,
            st.col_count,
            &st.current_items,
            paragraphs,
            index,
            st.current_height,
            st.layout.dpi,
        )
}

/// 되감긴 첫 줄의 저장 vpos 가 바로 앞 저장 줄들의 전진 합과 같은가.
///
/// 새 쪽의 첫 줄은 0(또는 제 문단 앞 간격)에서 시작한다. 되감긴 값이 앞 줄 k 개의 전진 합이면
/// 저장 사다리는 그 k 줄을 이미 새 쪽에 두고 센 것이고, 쪽 경계는 이 문단 앞이 아니라 k 줄
/// 앞이다. 그 줄들은 앞 쪽 좌표를 그대로 갖고 있어 이 문단 앞에서만 되감긴 것으로 보인다.
/// 이 자리는 저장본의 쪽 경계가 아니므로 문단이 들어가면 이어 놓는다
/// (156242702 문단 70~72: 62400, 64800 뒤 4800 = 2400 × 2. 한/글은 6쪽에 이어 인쇄한다).
pub(in crate::renderer::typeset) fn stored_restart_counts_preceding_lines(
    paragraphs: &[Paragraph],
    para_idx: usize,
    spacing_before: f64,
    dpi: f64,
) -> bool {
    let stored = |line: &&crate::model::paragraph::LineSeg| {
        !crate::renderer::typeset::is_synthetic_line_seg(line)
    };
    let Some(para) = paragraphs.get(para_idx) else {
        return false;
    };
    let Some(restart) = para.line_segs.iter().find(stored).map(|l| l.vertical_pos) else {
        return false;
    };
    if restart <= crate::renderer::px_to_hwpunit(spacing_before, dpi) {
        return false;
    }
    let restart = i64::from(restart);
    let mut counted = 0_i64;
    let mut below: Option<i32> = None;
    for line in paragraphs[..para_idx]
        .iter()
        .rev()
        .flat_map(|para| para.line_segs.iter().rev())
    {
        let advance = line.line_height.saturating_add(line.line_spacing);
        let end = line.vertical_pos.saturating_add(advance);
        // 앞 줄들끼리는 한 사다리로 이어져야 한다(간격·개체가 끼면 세지 않는다).
        if !stored(&line) || advance <= 0 || below.is_some_and(|top| top != end) {
            return false;
        }
        counted += i64::from(advance);
        if counted >= restart {
            return counted == restart;
        }
        below = Some(line.vertical_pos);
    }
    false
}

/// 이 쪽에서 되감긴 저장 사다리가 앞 쪽에 이미 놓인 줄까지 세고 있는가.
///
/// 되감긴 값이 앞 줄 k 개의 전진 합인데([`stored_restart_counts_preceding_lines`]) 그 가운데
/// 일부가 앞 쪽에 있으면, 저장 프레임의 앞부분은 앞 쪽에서 소비됐고 이 쪽의 흐름은 그만큼
/// 저장 좌표보다 위에 있다. 그 사다리가 끝나는 자리의 되감김은 이 쪽의 바닥이 아니다
/// (156356091 문단 81: 60000, 62400, 64800 뒤 문단 82 의 7200. 앞 두 줄은 6쪽에 있고 한/글은
/// 문단 95 의 vpos 0 을 넘어 7쪽 바닥까지 두 줄을 더 놓는다).
fn stored_restart_counts_lines_left_on_earlier_page(
    first: Option<&crate::renderer::pagination::PageItem>,
    paragraphs: &[Paragraph],
    para_idx: usize,
    dpi: f64,
) -> bool {
    use crate::renderer::pagination::PageItem;
    let valid = |para: &Paragraph| {
        para.controls.is_empty()
            && para.column_type == crate::model::paragraph::ColumnBreakType::None
            && !para.stored_text_partition_is_dirty()
            && !para.cell_format_vpos_dirty
            && !para.line_segs.is_empty()
            && para
                .line_segs
                .iter()
                .all(|line| !super::is_synthetic_line_seg(line) && !line.is_first_line_of_page())
    };
    let (owner, start) = match first {
        Some(PageItem::FullParagraph { para_index }) => (*para_index, 0),
        Some(PageItem::PartialParagraph {
            para_index,
            start_line,
            ..
        }) => (*para_index, *start_line),
        _ => return false,
    };
    let Some(placed) = paragraphs.get(owner..para_idx) else {
        return false;
    };
    if placed.len() < 2 || !placed.iter().all(valid) || start >= placed[0].line_segs.len() {
        return false;
    }
    // 이 쪽에 놓인 줄은 되감김 하나로 이어진 두 사다리여야 한다.
    let mut restart = None;
    let mut before_restart = 0_i64;
    let mut lines = placed
        .iter()
        .enumerate()
        .flat_map(|(at, para)| {
            let skip = if at == 0 { start } else { 0 };
            para.line_segs
                .iter()
                .enumerate()
                .skip(skip)
                .map(move |(index, line)| (at, index, line))
        })
        .peekable();
    while let Some((_, _, line)) = lines.next() {
        if restart.is_none() {
            before_restart += i64::from(line.line_height.saturating_add(line.line_spacing));
        }
        if let Some((at, index, next)) = lines.peek() {
            if next.vertical_pos < line.vertical_pos {
                if restart.is_some() || *index != 0 {
                    return false;
                }
                restart = Some((*at, i64::from(next.vertical_pos)));
            }
        }
    }
    restart.is_some_and(|(at, position)| {
        position > before_restart
            && stored_restart_counts_preceding_lines(paragraphs, owner + at, 0.0, dpi)
    })
}

/// A page starting in the middle of a continuous saved text ladder has a
/// different physical origin. A subsequent saved zero is stale if the first
/// line fits. Explicit breaks, objects and previously stored internal resets
/// do not participate in this repacking.
pub(in crate::renderer::typeset) fn continued_text_reset_is_stale(
    profile: crate::model::provenance::LayoutCompatibilityProfile,
    col_count: u16,
    items: &[crate::renderer::pagination::PageItem],
    paragraphs: &[Paragraph],
    para_idx: usize,
    current_height: f64,
    available: f64,
    dpi: f64,
) -> bool {
    use crate::renderer::pagination::PageItem;
    let Some(para) = paragraphs.get(para_idx) else {
        return false;
    };
    if col_count == 1
        && displaced_ladder_end_is_not_reached(
            profile,
            items,
            paragraphs,
            para_idx,
            current_height,
            dpi,
        )
        && para.line_segs.first().is_some_and(|line| {
            current_height + crate::renderer::hwpunit_to_px(line.line_height, dpi) < available
        })
    {
        return true;
    }
    if col_count == 1
        && !items.is_empty()
        && overflow_reset_now_fits(
            profile,
            paragraphs,
            para_idx,
            0,
            current_height,
            available,
            dpi,
        )
    {
        return true;
    }
    col_count == 1
        && (profile.hwpx_stored_layout()
            || carried_tail_fills_stored_page(profile, items, paragraphs, para_idx, available, dpi))
        && para.column_type == crate::model::paragraph::ColumnBreakType::None
        && para.controls.is_empty()
        && !para.text.trim().is_empty()
        && items.first().is_some_and(|item| {
            let PageItem::PartialParagraph {
                para_index,
                start_line,
                ..
            } = item
            else {
                return false;
            };
            let host = &paragraphs[*para_index];
            *start_line > 0
                && host.controls.is_empty()
                && host
                    .line_segs
                    .get(*start_line)
                    .zip(host.line_segs.get(*start_line - 1))
                    .is_some_and(|(current, previous)| {
                        current.vertical_pos > previous.vertical_pos
                            && !crate::renderer::typeset::is_synthetic_line_seg(current)
                            && !crate::renderer::typeset::is_synthetic_line_seg(previous)
                    })
                && paragraphs[*para_index..para_idx]
                    .iter()
                    .all(|p| p.controls.is_empty())
        })
        && para.line_segs.first().is_some_and(|line| {
            line.vertical_pos == 0
                && !crate::renderer::typeset::is_synthetic_line_seg(line)
                && line.line_height > 0
                && current_height + crate::renderer::hwpunit_to_px(line.line_height, dpi)
                    < available
        })
}

/// 이 쪽이 바로 앞 문단의 끝 줄로 시작하고, 저장 때에는 그 줄 아래에 이 문단의 첫 줄이 더
/// 들어가지 않았는가. 그 줄이 이 쪽으로 넘어왔으므로 저장 쪽의 넘침은 이미 풀렸다.
fn carried_tail_fills_stored_page(
    profile: crate::model::provenance::LayoutCompatibilityProfile,
    items: &[crate::renderer::pagination::PageItem],
    paragraphs: &[Paragraph],
    para_idx: usize,
    available: f64,
    dpi: f64,
) -> bool {
    use crate::renderer::pagination::PageItem;
    let Some(PageItem::PartialParagraph { para_index, .. }) = items.first() else {
        return false;
    };
    profile.hwp5_stored_pagination_layout()
        && !profile.session_edited()
        && *para_index + 1 == para_idx
        && paragraphs[*para_index]
            .line_segs
            .last()
            .zip(paragraphs[para_idx].line_segs.first())
            .is_some_and(|(last, next)| {
                let stored_bottom = last
                    .vertical_pos
                    .saturating_add(last.line_height)
                    .saturating_add(last.line_spacing)
                    .saturating_add(next.line_height);
                crate::renderer::hwpunit_to_px(stored_bottom, dpi) > available
            })
}

/// 앞 문단의 줄이 줄어 저장 흐름보다 위로 당겨진 구간인가.
///
/// 번호를 그리는 문단처럼 다시 나눈 글이 저장 때보다 적은 줄에 들어가면, 같은 저장 쪽의 뒤
/// 문단은 그만큼 당겨진 원점과 함께 원래 원점을 남긴다. 그 흔적부터 다음 명시적 나눔까지는
/// 자동 쪽 경계를 만든 높이가 더는 없다.
fn follows_shortened_rows(paragraphs: &[Paragraph], index: usize) -> bool {
    paragraphs[..=index]
        .iter()
        .rev()
        .scan(true, |inside, para| {
            let current = *inside;
            *inside = para.column_type == crate::model::paragraph::ColumnBreakType::None;
            current.then_some(para)
        })
        .any(|para| lifted_origin_hu(para) > 0)
}

/// 앞줄이 줄어 저장 원점보다 위로 옮긴 거리(HWPUNIT). 옮기지 않았으면 0.
fn lifted_origin_hu(para: &Paragraph) -> i32 {
    para.layout_stored_first_origin
        .zip(para.line_segs.first())
        .map_or(0, |(stored, line)| stored.saturating_sub(line.vertical_pos))
}

/// `from` 부터 놓는 조각에서 앞줄이 줄어 넘침이 사라진 첫 되감김 줄. 쪽 경계가 아니다.
#[allow(clippy::too_many_arguments)]
pub(in crate::renderer::typeset) fn vanished_reset_line(
    st: &super::super::TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &super::super::FormattedParagraph,
    paragraphs: &[Paragraph],
    from: usize,
    available: f64,
    dpi: f64,
) -> Option<usize> {
    if st.col_count != 1 {
        return None;
    }
    let line = (from + 1..para.line_segs.len().min(fmt.line_count()))
        .find(|&line| para.line_segs[line].vertical_pos < para.line_segs[line - 1].vertical_pos)?;
    let spacing = if from == 0 { fmt.spacing_before } else { 0.0 };
    overflow_reset_now_fits(
        st.profile,
        paragraphs,
        para_idx,
        line,
        st.current_height + spacing + fmt.line_advances_sum(from..line),
        available,
        dpi,
    )
    .then_some(line)
}

/// 이 자동 되감김은 저장 때의 넘침이 만들었고, 줄이 줄어든 지금 흐름에서는 들어가는가.
///
/// `break_line` 은 되감긴 줄이다. 0 이면 문단 전체가 새 쪽에서 시작한 것이다. 앞줄 아래에 이
/// 줄을 더한 저장 끝이 본문을 넘어야 넘침이 만든 경계이며, 다른 까닭으로 넘긴 경계는 그대로
/// 둔다(문서 #851: 두 줄이던 〈표 2-3〉 제목이 한 줄이 되어 21쪽에 글이 한 줄 더 들어간다).
pub(in crate::renderer::typeset) fn overflow_reset_now_fits(
    profile: crate::model::provenance::LayoutCompatibilityProfile,
    paragraphs: &[Paragraph],
    para_idx: usize,
    break_line: usize,
    line_top: f64,
    available: f64,
    dpi: f64,
) -> bool {
    use crate::renderer::hwpunit_to_px;
    if profile.session_edited()
        || !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
    {
        return false;
    }
    let Some(para) = paragraphs.get(para_idx) else {
        return false;
    };
    let previous = match break_line.checked_sub(1) {
        Some(line) => Some((para, line)),
        None => para_idx
            .checked_sub(1)
            .and_then(|index| paragraphs.get(index))
            .and_then(|prev| Some((prev, prev.line_segs.len().checked_sub(1)?))),
    };
    let Some(((owner, last), line)) = previous
        .and_then(|(owner, index)| Some((owner, owner.line_segs.get(index)?)))
        .zip(para.line_segs.get(break_line))
    else {
        return false;
    };
    if !para.controls.is_empty()
        || !owner.controls.is_empty()
        || (break_line == 0 && para.column_type != crate::model::paragraph::ColumnBreakType::None)
        || line.vertical_pos != 0
        || line.is_first_line_of_page()
        || line.is_first_line_of_column()
        || line.line_height <= 0
        || [last, line]
            .iter()
            .any(|line| crate::renderer::typeset::is_synthetic_line_seg(line))
    {
        return false;
    }
    let height = hwpunit_to_px(line.line_height, dpi);
    let stored_top = last
        .vertical_pos
        .saturating_add(lifted_origin_hu(owner))
        .saturating_add(last.line_height)
        .saturating_add(last.line_spacing);
    hwpunit_to_px(stored_top, dpi) + height > available
        && line_top + height <= available
        && follows_shortened_rows(paragraphs, para_idx)
}

/// 앞 문단의 저장 줄이 지금 쪽 안에서 어긋난 사다리에 있고, 흐름이 그 끝에 이르지 않았는가.
///
/// 그 사다리가 센 앞부분은 이 쪽에 없으므로, 사다리의 끝이 쪽 바닥이어도 지금 흐름은 거기까지
/// 오지 않았다. 이어지는 자동 되감김은 이 쪽의 경계가 아니다(#10986: 7쪽 첫 문단 65060 다음이
/// 25680 이고, 한/글은 되감긴 문단 112~114 를 같은 쪽에 채운다). 흐름이 저장 끝까지 왔으면
/// 경계를 그대로 쓴다.
fn displaced_ladder_end_is_not_reached(
    profile: crate::model::provenance::LayoutCompatibilityProfile,
    items: &[crate::renderer::pagination::PageItem],
    paragraphs: &[Paragraph],
    para_idx: usize,
    current_height: f64,
    dpi: f64,
) -> bool {
    use crate::renderer::hwpunit_to_px;
    use crate::renderer::pagination::PageItem;
    if profile.session_edited()
        || !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
        || !paragraphs.get(para_idx).is_some_and(|para| {
            para.column_type == crate::model::paragraph::ColumnBreakType::None
                && para.controls.is_empty()
        })
    {
        return false;
    }
    let Some(previous) = para_idx.checked_sub(1) else {
        return false;
    };
    let Some(start) = crate::renderer::height_cursor::displaced_ladder_start(paragraphs, previous)
    else {
        return false;
    };
    // 되감김의 앞뒤 문단이 모두 이 쪽에 있어야 쪽 안에서 어긋난 것이다.
    let on_page = |index: usize| {
        items.iter().any(
            |item| matches!(item, PageItem::FullParagraph { para_index } if *para_index == index),
        )
    };
    if !(start - 1..=previous).all(on_page) {
        return false;
    }
    // 되감긴 자리보다 위에 저장된 글이 이 쪽에 있으면 사다리의 앞부분은 이 쪽에 있다. 쪽 끝에
    // 감춘 빈 줄이 바닥에 멈췄다가 조금 되감긴 것이므로 뒤의 되감김은 새 쪽을 연다.
    let restart = paragraphs[start].line_segs[0].vertical_pos;
    let head_is_on_page = items.iter().any(|item| {
        let (PageItem::FullParagraph { para_index }
        | PageItem::PartialParagraph { para_index, .. }) = item
        else {
            return false;
        };
        *para_index < start
            && paragraphs[*para_index]
                .line_segs
                .first()
                .is_some_and(|line| line.vertical_pos < restart)
    });
    if head_is_on_page {
        return false;
    }
    let Some((stored_end, advance)) = stored_tail_end_and_advance_hu(&paragraphs[previous]) else {
        return false;
    };
    let missing_head = hwpunit_to_px(restart, dpi);
    let ahead = hwpunit_to_px(stored_end, dpi) - current_height;
    ahead > hwpunit_to_px(advance.max(0), dpi) * 1.5 && ahead <= missing_head
}

/// A blank at an automatic reset may fit at the end of a shortened body frame.
/// The blank still consumes its entire stored advance. The following paragraph
/// keeps the new source page and enters it with its own stored origin.
pub(in crate::renderer::typeset) fn stored_blank_prefix_fits_reduced_frame(
    st: &super::super::TypesetState,
    paragraphs: &[Paragraph],
    index: usize,
    styles: &ResolvedStyleSet,
) -> bool {
    use crate::model::paragraph::ColumnBreakType;
    use crate::renderer::pagination::PageItem;

    let Some((before, paragraph)) = index
        .checked_sub(1)
        .and_then(|previous| paragraphs.get(previous).zip(paragraphs.get(index)))
    else {
        return false;
    };
    let [line] = paragraph.line_segs.as_slice() else {
        return false;
    };
    let advance = line.line_height.saturating_add(line.line_spacing);
    if st.col_count != 1
        || !st.profile.hwp5_stored_pagination_layout()
        || st.profile.session_edited()
        || st.profile.hwp3_layout()
        || st.hide_empty_line
        || st.current_items.is_empty()
        || st.current_endnote_flow
        || st.current_start_height != 0.0
        || st.wrap_around_cs >= 0
        || paragraph.column_type != ColumnBreakType::None
        || paragraph.stored_text_partition_is_dirty()
        || paragraph.cell_format_vpos_dirty
        || !paragraph.text.is_empty()
        || !paragraph.controls.is_empty()
        || line.vertical_pos != 0
        || line.is_first_line_of_page()
        || line.is_first_line_of_column()
        || super::is_synthetic_line_seg(line)
        || line.line_height <= 0
        || line.line_spacing < 0
        || styles
            .para_styles
            .get(paragraph.para_shape_id as usize)
            .is_none_or(|style| {
                style.page_break_before || style.spacing_before != 0.0 || style.spacing_after != 0.0
            })
        || !paragraphs.get(index + 1).is_some_and(|next| {
            next.column_type == ColumnBreakType::None
                && next.line_segs.first().is_some_and(|next_line| {
                    next_line.vertical_pos == advance && !super::is_synthetic_line_seg(next_line)
                })
        })
    {
        return false;
    }

    let dpi = st.layout.dpi;
    let needed = hwpunit_to_px(advance, dpi);
    let occupied = st
        .visible_float_exclusions
        .iter()
        .map(|region| region.bottom)
        .fold(st.current_height, f64::max);
    let capacity = st.available_height();
    if occupied + needed > capacity {
        return false;
    }
    // A retained source origin on the preceding owner proves a projection in
    // this frame. A certified positive opening also leaves source space behind
    // when the preceding paragraph has already been placed on the earlier page.
    let shifted = |p: &Paragraph| {
        p.layout_stored_first_origin
            .zip(p.line_segs.first())
            .map_or(0, |(original, first)| {
                original.saturating_sub(first.vertical_pos)
            })
    };
    let removed = shifted(before);
    if removed > 0 && occupied + hwpunit_to_px(removed, dpi) + needed > capacity {
        return true;
    }
    let Some(PageItem::FullParagraph {
        para_index: opening,
    }) = st.current_items.first()
    else {
        return false;
    };
    let Some((preceding_index, first)) = opening
        .checked_sub(1)
        .zip(paragraphs.get(*opening).and_then(|p| p.line_segs.first()))
    else {
        return false;
    };
    if first.vertical_pos <= 0
        || super::is_synthetic_line_seg(first)
        || !st.pages.iter().rev().nth(1).is_some_and(|page| {
            page.section_index == st.section_index
                && page.column_contents.last().is_some_and(|column| {
                    matches!(column.items.last(), Some(PageItem::FullParagraph { para_index })
                        if *para_index == preceding_index)
                })
        })
    {
        return false;
    }
    let preceding = &paragraphs[preceding_index];
    let preceding_opening_blank = preceding.text.is_empty()
        && preceding.controls.is_empty()
        && matches!(preceding.line_segs.as_slice(), [previous]
            if previous.vertical_pos == 0
                && previous.line_height.saturating_add(previous.line_spacing) == first.vertical_pos);
    if shifted(preceding) <= 0 && !preceding_opening_blank {
        return false;
    }
    stored_tail_end_and_advance_hu(before).is_some_and(|(source_end, _)| {
        let original_end = occupied + hwpunit_to_px(first.vertical_pos, dpi);
        original_end.max(hwpunit_to_px(source_end, dpi)) + needed > capacity
    })
}

/// 현재 실제 페이지가 저장 프레임의 중간부터 시작하는지 실제 앞뒤 소유로 확인한다.
/// 저장 prefix가 이전 실제 페이지에서 소비됐으면 다음 자동 reset도 재배분 대상이다.
#[derive(Clone, Copy)]
enum StoredFramePrefix {
    /// 원본이 저장 프레임 중간에서 시작해 앞부분이 입력에 없다.
    OmittedFromInput,
    /// 앞 실제 쪽이 같은 원본 프레임의 앞부분을 이미 수용했다.
    ConsumedOnEarlierPage,
    /// 이 쪽의 사다리가 앞 쪽에 놓인 줄까지 세어 저장 끝이 실제 흐름보다 아래에 있다.
    /// 되감김 앞의 빈 줄도 쪽 바닥의 꼬리가 아니라 이 쪽의 줄이다.
    CountsLinesOnEarlierPage,
}

pub(in crate::renderer::typeset) fn stored_frame_prefix_consumed_before_page(
    st: &super::super::TypesetState,
    paragraphs: &[Paragraph],
    index: usize,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
) -> bool {
    stored_frame_prefix(st, paragraphs, index, styles).is_some()
}

/// 사라진 prefix와 이미 이월한 prefix를 빈 꼬리의 점유 근거로 혼동하지 않는다.
/// 이전 쪽에서 소비한 프레임의 빈 꼬리는 기존 저장 경계 흡수가 처리한다.
/// 입력에 없는 prefix를 재기준했거나 실제 재조판한 경우는 빈 줄도 수용한다.
pub(in crate::renderer::typeset) fn stored_tail_boundary_invalidated_at_current_flow(
    st: &super::super::TypesetState,
    paragraphs: &[Paragraph],
    index: usize,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
) -> bool {
    continued_text_reset_is_stale(
        st.profile,
        st.col_count,
        &st.current_items,
        paragraphs,
        index,
        st.current_height,
        st.available_height(),
        st.layout.dpi,
    ) || (st.col_count == 1
        && crate::renderer::typeset::stored_reset_ownership::closed_float_reset_is_stale(
            st.profile,
            paragraphs,
            index,
            &st.current_items,
            st.vpos_page_base.or(st.vpos_lazy_base),
            st.current_height,
            st.layout.dpi,
        ))
        || matches!(
            stored_frame_prefix(st, paragraphs, index, styles),
            Some(StoredFramePrefix::OmittedFromInput | StoredFramePrefix::CountsLinesOnEarlierPage)
        )
        || stored_page_boundary_invalidated_by_reflow(
            st.profile,
            st.col_count,
            &st.current_items,
            paragraphs,
            index,
            st.current_height,
            st.layout.dpi,
        )
}

/// 편집이 앞 쪽이나 이 쪽의 글, 또는 `para_idx`를 옮겼는가. 옮기지 않은 쪽은 문서를 열었을 때와 같은
/// 저장 위치를 가지므로 쪽 경계도 열 때와 똑같이 읽는다.
fn edit_moved_near(
    st: &super::super::TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
) -> bool {
    let moved = |index: usize| {
        paragraphs
            .get(index)
            .is_none_or(|para| para.stored_flow_shifted)
    };
    let previous_page = st
        .pages
        .iter()
        .rev()
        .nth(1)
        .into_iter()
        .flat_map(|page| &page.column_contents)
        .flat_map(|column| &column.items);
    moved(para_idx)
        || previous_page
            .chain(&st.current_items)
            .any(|item| moved(item.para_index()))
}

fn stored_frame_prefix(
    st: &super::super::TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
) -> Option<StoredFramePrefix> {
    use crate::renderer::pagination::PageItem;
    if st.col_count != 1
        || (st.profile.session_edited() && edit_moved_near(st, paragraphs, para_idx))
        || st.profile.hwp3_layout()
        || !(st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
        || paragraphs.get(para_idx).is_none_or(|para| {
            para.column_type != crate::model::paragraph::ColumnBreakType::None
                || para
                    .line_segs
                    .first()
                    .is_some_and(|line| line.is_first_line_of_page())
        })
    {
        return None;
    }
    // 파일 첫 문단의 완전한 표가 확정 source 축의 0 물리 원점에 놓였다면,
    // 옛 저장 프레임의 앞부분은 이 파일에 없다. 그 자동 경계를 다시 적용하면
    // 실제 남은 공간에 들어가는 제목을 다음 쪽으로 밀게 된다.
    if !st.current_endnote_flow
        && st.current_start_height == 0.0
        && st
            .pages
            .iter()
            .rev()
            .skip(1)
            .all(|page| page.section_index != st.section_index)
    {
        if let Some(PageItem::Table {
            para_index: 0,
            control_index,
        }) = st.current_items.first()
        {
            if let Some(first) = paragraphs.first().filter(|first| {
                !first.cell_format_vpos_dirty
                    && crate::renderer::stored_frame_boundary::owns_saved_object_line(first)
            }) {
                let source = match &first.source_line_seg_vertical_pos {
                    Some(positions) if positions.len() == first.line_segs.len() => positions[0],
                    Some(_) => return None,
                    None => first.line_segs[0].vertical_pos,
                };
                let certified = st
                    .inline_placements
                    .get(&(0, *control_index))
                    .and_then(|placement| placement.stored_column_frame)
                    .is_some_and(|frame| {
                        frame.source_origin_hu == source
                            && source > 0
                            && frame.column_anchor_y == 0.0
                    });
                if certified {
                    return Some(StoredFramePrefix::OmittedFromInput);
                }
            }
        }
    }
    if page_opens_with_counted_lines(st, paragraphs, para_idx) {
        return Some(StoredFramePrefix::CountsLinesOnEarlierPage);
    }
    // A close tail alone cannot identify the frame: a genuinely consumed
    // prefix can be shorter than the line-metric tolerance. The old opening
    // prefix stops owning this ladder only after complete accepted paragraphs
    // actually start another source frame, using paint's same origin query.
    let accepted_source_restart = st.current_items.windows(2).any(|pair| {
        let (
            PageItem::FullParagraph { para_index: before },
            PageItem::FullParagraph { para_index: after },
        ) = (&pair[0], &pair[1])
        else {
            return false;
        };
        paragraphs
            .get(*before)
            .zip(paragraphs.get(*after))
            .is_some_and(|(before, after)| {
                [before, after].iter().all(|para| {
                    !para.stored_text_partition_is_dirty()
                        && !para.cell_format_vpos_dirty
                        && !para.line_segs.is_empty()
                        && para
                            .line_segs
                            .iter()
                            .all(|line| !super::is_synthetic_line_seg(line))
                }) && (crate::renderer::height_cursor::paragraph_origin_rewinds(before, after)
                    // #8480 완전히 수용한 본문 안에서도 첫 줄의 이전 저장 축이 끝난다.
                    // 다음 문단이 마지막 줄의 전진을 이어받아야 새 축을 확정한다.
                    || (before.controls.is_empty()
                        && crate::renderer::height_cursor::last_stored_restart(before).is_some()
                        && before.line_segs.last().zip(after.line_segs.first()).is_some_and(|(last, next)| {
                            last.vertical_pos.checked_add(last.line_height)
                                .and_then(|end| end.checked_add(last.line_spacing)) == Some(next.vertical_pos)
                        })))
            })
    });
    if accepted_source_restart {
        return None;
    }
    // 완전한 TAC 줄이 새 단의 원점에서 수용되고 뒤 저장 줄까지 같은
    // 전진 끝으로 이어지면 새 저장 프레임이 이미 확립됐다. 옛 host의
    // 양수 vpos만 보고 그 뒤 모든 쪽 경계를 무효화하지 않는다.
    // 배치와 post_flow가 확인한 동일한 placement·줄 전진 결과를 읽는다.
    if st.current_start_height == 0.0
        && !st.current_endnote_flow
        && crate::renderer::float_placement::restarted_tac::accepted_column_origin(
            &st.current_items,
            &st.inline_placements,
            paragraphs,
            styles,
            st.layout.dpi,
        )
        .is_some_and(|(_, origin)| st.vpos_page_base == Some(origin))
    {
        return None;
    }
    let previous_page = st
        .pages
        .iter()
        .rev()
        .nth(1)
        .filter(|page| page.section_index == st.section_index)?;
    let previous_items = &previous_page.column_contents.last()?.items;
    let previous = previous_items.last()?;
    let first = st.current_items.first()?;
    let complete_tac_source = |para: &Paragraph| {
        matches!(para.controls.as_slice(), [crate::model::control::Control::Table(table)]
            if table.common.treat_as_char)
    };
    let (owner, start) = match first {
        PageItem::FullParagraph { para_index } => (*para_index, 0),
        PageItem::PartialParagraph {
            para_index,
            start_line,
            ..
        } => (*para_index, *start_line),
        PageItem::Table {
            para_index,
            control_index: 0,
        } if paragraphs.get(*para_index).is_some_and(complete_tac_source) => (*para_index, 0),
        _ => return None,
    };
    let para = paragraphs.get(owner)?;
    let valid_source = |para: &Paragraph| {
        !para.stored_text_partition_is_dirty()
            && !para.cell_format_vpos_dirty
            && (para.controls.is_empty() || complete_tac_source(para))
            && para.column_type == crate::model::paragraph::ColumnBreakType::None
            && !para.line_segs.is_empty()
            && para
                .line_segs
                .iter()
                .all(|line| !super::is_synthetic_line_seg(line))
            && para
                .source_line_seg_vertical_pos
                .as_ref()
                .is_none_or(|source| source.len() == para.line_segs.len())
    };
    let position = |para: &Paragraph, index: usize| {
        para.source_line_seg_vertical_pos
            .as_ref()
            .map_or(para.line_segs[index].vertical_pos, |source| source[index])
    };
    if !valid_source(para)
        || start >= para.line_segs.len()
        || position(para, start) <= 0
        || para.line_segs[start].is_first_line_of_page()
    {
        return None;
    }
    if start > 0 {
        // 현재 조각 바로 앞 줄을 이전 실제 페이지가 소유했고, 저장 축은 이어진다.
        // 일부 저장 줄만 있는 HWPX에서 앞쪽 누락 줄을 복원하면 뒤의 원본
        // 좌표가 양수 방향으로 이동한다. 이 이전 쪽에서 합성 줄을 실제로
        // 소비해 원본의 한 쪽을 나눠 가진 경우, 새 쪽의 양수 원점을 0으로
        // 재기준했다고 해서 뒤의 원본 reset까지 새 물리 경계로 볼 수 없다.
        let reconstructed_prefix = st.profile.hwpx_stored_layout()
            && para.line_segs[start].vertical_pos > position(para, start)
            && previous_items.iter().any(|item| {
                matches!(
                    item,
                    PageItem::FullParagraph { .. } | PageItem::PartialParagraph { .. }
                ) && paragraphs
                    .get(item.para_index())
                    .is_some_and(crate::renderer::para_has_no_stored_line_segs)
            });
        return (matches!(previous,
            PageItem::PartialParagraph { para_index, end_line, .. }
            if *para_index == owner && *end_line == start)
            && position(para, start) > position(para, start - 1)
            && ((0..start).any(|line| position(para, line) == 0)
                || consumed_float_body_prefix(previous_items, para, owner, start)
                || stored_frame_follows_counted_page(
                    st,
                    paragraphs,
                    owner,
                    position(para, start),
                )
                || reconstructed_prefix))
            .then_some(StoredFramePrefix::ConsumedOnEarlierPage);
    }
    let before_index = owner.checked_sub(1)?;
    let before = paragraphs
        .get(before_index)
        .filter(|para| valid_source(para))?;
    let complete = match previous {
        PageItem::FullParagraph { para_index } => *para_index == before_index,
        PageItem::PartialParagraph {
            para_index,
            end_line,
            ..
        } => *para_index == before_index && *end_line == before.line_segs.len(),
        PageItem::Table {
            para_index,
            control_index: 0,
        } => *para_index == before_index && complete_tac_source(before),
        _ => false,
    };
    let last = before.line_segs.len() - 1;
    // 실제 쪽이 같은 저장 프레임의 중간에서 시작하면 다음 자동 reset은
    // 이미 소비한 prefix를 다시 쪽 나눌 근거가 아니다.
    // 완전한 TAC 표도 저장 줄 소유자이므로 텍스트 항목과 함께 확인한다.
    let continued_source_frame = position(before, 0) > 0
        && position(para, 0)
            >= position(before, last).saturating_add(before.line_segs[last].line_height);
    (complete
        && (continued_source_frame
            || ((1..=last).any(|line| {
                position(before, line) == 0
                    && position(before, line - 1) > 0
                    && !before.line_segs[line].is_first_line_of_page()
            }) && position(para, 0)
                == position(before, last)
                    .saturating_add(before.line_segs[last].line_height)
                    .saturating_add(before.line_segs[last].line_spacing))))
    .then_some(StoredFramePrefix::ConsumedOnEarlierPage)
}

/// 지금 쪽이 앞 쪽의 줄까지 센 사다리로 시작하는가.
fn page_opens_with_counted_lines(
    st: &super::super::TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
) -> bool {
    st.col_count == 1
        && !st.profile.session_edited()
        && !st.profile.hwp3_layout()
        && (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
        && !st.current_endnote_flow
        && st.current_start_height == 0.0
        && stored_restart_counts_lines_left_on_earlier_page(
            st.current_items.first(),
            paragraphs,
            para_idx,
            st.layout.dpi,
        )
}

/// 지금 쪽이 앞 저장 쪽에 속한 줄로 시작하고, 그 뒤의 저장 쪽 시작(0)부터 `para_idx`의 앞
/// `lines`줄까지 글 문단만 이어지는가. 그 줄들은 이 쪽의 저장 좌표에 들어 있지 않다.
pub(in crate::renderer::typeset) fn page_opens_with_previous_frame_lines(
    st: &super::super::TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
    lines: usize,
) -> bool {
    use crate::renderer::pagination::PageItem;
    if st.col_count != 1 || st.profile.session_edited() || st.current_endnote_flow {
        return false;
    }
    let (owner, start) = match st.current_items.first() {
        Some(PageItem::FullParagraph { para_index }) => (*para_index, 0),
        Some(PageItem::PartialParagraph {
            para_index,
            start_line,
            ..
        }) => (*para_index, *start_line),
        _ => return false,
    };
    let Some(placed) = paragraphs.get(owner..=para_idx) else {
        return false;
    };
    if !placed.iter().all(|para| {
        para.controls.is_empty()
            && para.column_type == crate::model::paragraph::ColumnBreakType::None
            && !para.stored_text_partition_is_dirty()
            && !para.cell_format_vpos_dirty
            && !para.line_segs.is_empty()
            && para
                .line_segs
                .iter()
                .all(|line| !super::is_synthetic_line_seg(line))
    }) {
        return false;
    }
    let Some((last, before)) = placed.split_last() else {
        return false;
    };
    let mut tops = before
        .iter()
        .flat_map(|para| &para.line_segs)
        .chain(last.line_segs.iter().take(lines))
        .skip(start)
        .map(|line| line.vertical_pos);
    if tops.next().is_none_or(|top| top <= 0) {
        return false;
    }
    // 저장 쪽 시작은 정확히 하나다. 둘 이상이면 이 쪽의 저장 하단이 어느 쪽 것인지 알 수 없다.
    let mut previous = i32::MIN;
    let mut restarts = 0;
    for top in tops {
        if top < previous {
            return false;
        }
        if top == 0 {
            restarts += 1;
            previous = 0;
        } else if restarts > 0 {
            previous = top;
        }
    }
    // 맨 끝 줄이 바로 그 시작이면 이 쪽에 놓인 저장 쪽 내용이 아직 없다. 보통의 쪽 경계다.
    restarts == 1 && previous > 0
}

/// 지금 쪽의 저장 좌표가, 이 쪽이나 앞선 쪽에서 시작한 어긋남 때문에 실제 흐름보다 아래인가.
/// 문단 안에 되감김이 있을 때만 묻는다.
pub(in crate::renderer::typeset) fn page_counts_lines_left_earlier(
    st: &super::super::TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
) -> bool {
    use crate::renderer::pagination::PageItem;
    if !paragraphs.get(para_idx).is_some_and(|para| {
        para.line_segs
            .windows(2)
            .any(|pair| pair[1].vertical_pos < pair[0].vertical_pos)
    }) {
        return false;
    }
    if page_opens_with_counted_lines(st, paragraphs, para_idx) {
        return true;
    }
    let (owner, start) = match st.current_items.first() {
        Some(PageItem::FullParagraph { para_index }) => (*para_index, 0),
        Some(PageItem::PartialParagraph {
            para_index,
            start_line,
            ..
        }) => (*para_index, *start_line),
        _ => return false,
    };
    st.col_count == 1
        && !st.profile.session_edited()
        && paragraphs
            .get(owner)
            .and_then(|para| para.line_segs.get(start))
            .is_some_and(|line| {
                line.vertical_pos > 0
                    && stored_frame_follows_counted_page(st, paragraphs, owner, line.vertical_pos)
            })
}

/// 앞 쪽들이 저장 프레임의 중간에서 이어졌고, 그 시작이 앞 쪽의 줄까지 센 사다리인가.
///
/// [`stored_restart_counts_lines_left_on_earlier_page`]가 참인 쪽은 저장 0 을 넘겨 줄을 더 담는다.
/// 그러면 다음 쪽은 저장 프레임의 중간에서 시작하고, 이 관계는 뒤 쪽으로 이어진다. 앞 쪽의
/// 흐름이 다른 까닭(표 높이 차이 등)으로 저장 좌표와 어긋난 경우에는 뒤의 되감김을 따라야
/// 어긋남이 그 쪽에서 끝나므로, 시작한 쪽을 찾지 못하면 받지 않는다.
fn stored_frame_follows_counted_page(
    st: &super::super::TypesetState,
    paragraphs: &[Paragraph],
    owner: usize,
    first_line_top: i32,
) -> bool {
    use crate::renderer::pagination::PageItem;
    let (mut owner, mut top) = (owner, first_line_top);
    for page in st
        .pages
        .iter()
        .rev()
        .skip(1)
        .take_while(|page| page.section_index == st.section_index)
    {
        let [column] = page.column_contents.as_slice() else {
            return false;
        };
        let Some(opening) = stored_frame_opening_on_page(&column.items, paragraphs, owner, top)
        else {
            return false;
        };
        let first = column.items.first();
        if stored_restart_counts_lines_left_on_earlier_page(
            first,
            paragraphs,
            opening,
            st.layout.dpi,
        ) {
            return true;
        }
        let (index, line) = match first {
            Some(PageItem::FullParagraph { para_index }) => (*para_index, 0),
            Some(PageItem::PartialParagraph {
                para_index,
                start_line,
                ..
            }) => (*para_index, *start_line),
            _ => return false,
        };
        let Some(line) = paragraphs
            .get(index)
            .and_then(|para| para.line_segs.get(line))
        else {
            return false;
        };
        (owner, top) = (index, line.vertical_pos);
    }
    false
}

/// `owner` 의 `top` 까지 끊김 없이 이어진 저장 사다리의 0 이 이 쪽의 첫 줄 뒤에 놓였으면 그 문단.
fn stored_frame_opening_on_page(
    items: &[crate::renderer::pagination::PageItem],
    paragraphs: &[Paragraph],
    owner: usize,
    top: i32,
) -> Option<usize> {
    use crate::renderer::pagination::PageItem;
    let mut below = top;
    for (at, item) in items.iter().enumerate().rev() {
        let (index, range) = match item {
            PageItem::FullParagraph { para_index } => (*para_index, None),
            PageItem::PartialParagraph {
                para_index,
                start_line,
                end_line,
            } => (*para_index, Some((*start_line, *end_line))),
            _ => return None,
        };
        let para = paragraphs.get(index).filter(|para| {
            index <= owner
                && para.controls.is_empty()
                && !para.stored_text_partition_is_dirty()
                && !para.cell_format_vpos_dirty
        })?;
        let (start, end) = range.unwrap_or((0, para.line_segs.len()));
        for (offset, line) in para.line_segs.get(start..end)?.iter().enumerate().rev() {
            let bottom = line
                .vertical_pos
                .saturating_add(line.line_height)
                .saturating_add(line.line_spacing);
            if super::is_synthetic_line_seg(line) || below != bottom {
                return None;
            }
            if line.vertical_pos == 0 {
                return (at > 0 || offset > 0).then_some(index);
            }
            below = line.vertical_pos;
        }
    }
    None
}

/// 표 밴드가 같은 문단의 앞뒤 조각 사이에 놓이면 이전 쪽에서 저장 줄의
/// 시작 부분을 이미 소비했다. 저장 축의 원점이 0이 아니어도 같은 프레임이다.
fn consumed_float_body_prefix(
    previous_items: &[crate::renderer::pagination::PageItem],
    para: &Paragraph,
    owner: usize,
    start: usize,
) -> bool {
    use crate::renderer::pagination::PageItem;

    let [.., PageItem::PartialParagraph {
        para_index: prefix,
        start_line: 0,
        end_line: before_table,
    }, PageItem::Table {
        para_index: table_host,
        ..
    }, PageItem::PartialParagraph {
        start_line: after_table,
        ..
    }] = previous_items
    else {
        return false;
    };
    *prefix == owner
        && table_host.checked_add(1) == Some(owner)
        && *after_table == *before_table
        && start > *before_table
        && before_table.checked_sub(1).is_some_and(|previous| {
            para.line_segs
                .get(previous)
                .zip(para.line_segs.get(*before_table))
                .is_some_and(|(before, after)| after.vertical_pos < before.vertical_pos)
        })
}

/// 위쪽에서 시작한 큰 개체 줄도 끝까지 소비했다면 다음 저장 프레임의 경계를 따른다.
/// 저장 시작 위치의 수치 문턱으로 그 줄의 물리 점유를 대신하지 않는다.
pub(super) fn saved_object_frame_reset_at_current_flow(
    paragraphs: &[Paragraph],
    index: usize,
    current_items: &[crate::renderer::pagination::PageItem],
    body_height: f64,
    dpi: f64,
) -> bool {
    let Some(previous) = index.checked_sub(1).and_then(|i| paragraphs.get(i)) else {
        return false;
    };
    let Some(current) = paragraphs.get(index) else {
        return false;
    };
    // 실제 쪽이 앞 개체 전체를 소유해야 그 뒤의 저장 경계를 사용할 수 있다.
    // 저장 줄 높이와 표 측정 높이는 바깥여백·줄 끝 간격의 계상 범위가 달라,
    // 두 끝 좌표의 정확한 수치 일치를 소유 근거로 사용하지 않는다.
    let previous_is_complete = current_items.last().is_some_and(|item| {
        matches!(item,
            crate::renderer::pagination::PageItem::Table { para_index, .. }
            | crate::renderer::pagination::PageItem::FullParagraph { para_index }
            if Some(*para_index) == index.checked_sub(1))
    });
    if !previous_is_complete {
        return false;
    }
    if !crate::renderer::stored_frame_boundary::owns_saved_object_line(previous)
        || current.stored_text_partition_is_dirty()
        || current.cell_format_vpos_dirty
        || !current
            .controls
            .iter()
            .all(crate::renderer::control_is_body_flow_neutral_marker)
    {
        return false;
    }
    let Some(first) = current.line_segs.first().filter(|line| {
        line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
    }) else {
        return false;
    };
    // 사다리 재구성 전의 source 축은 직렬화와 쪽 소속의 독립 근거다.
    // 편집된 줄은 위에서 제외하며 snapshot과 현재 줄의 대응도 확인한다.
    let source_position = |para: &Paragraph, line: usize| match &para.source_line_seg_vertical_pos {
        Some(source) if source.len() == para.line_segs.len() => source.get(line).copied(),
        Some(_) => None,
        None => para.line_segs.get(line).map(|line| line.vertical_pos),
    };
    let Some(previous_top) = source_position(previous, 0) else {
        return false;
    };
    let Some(current_top) = source_position(current, 0) else {
        return false;
    };
    let previous_line = &previous.line_segs[0];
    let painted_end = previous_top.saturating_add(previous_line.line_height);
    let previous_end = painted_end.saturating_add(previous_line.line_spacing);
    let mut source_first = first.clone();
    source_first.vertical_pos = current_top;
    crate::renderer::stored_frame_boundary::saved_positive_frame_reset(
        Some((previous_top, previous_end)),
        &source_first,
        crate::renderer::px_to_hwpunit(body_height, dpi),
    )
}
use crate::renderer::hwpunit_to_px;
use crate::renderer::style_resolver::ResolvedStyleSet;

/// 재조판으로 재기준한 좌표를 저장 쪽 경계의 증거로 다시 사용하지 않는다.
/// 직렬화용으로 보존한 원본 좌표와 해당 저장 줄의 진행량을 같은 축에서 읽는다.
pub(in crate::renderer::typeset) fn stored_tail_end_and_advance_hu(
    para: &Paragraph,
) -> Option<(i32, i32)> {
    if para.stored_text_partition_is_dirty() {
        return None;
    }
    let (index, line) = para
        .line_segs
        .iter()
        .enumerate()
        .rev()
        .find(|(_, line)| !crate::renderer::typeset::is_synthetic_line_seg(line))?;
    let source_vpos = para
        .source_line_seg_vertical_pos
        .as_ref()
        .and_then(|positions| positions.get(index).copied())
        .unwrap_or(line.vertical_pos);
    let advance = line.line_height.saturating_add(line.line_spacing);
    Some((source_vpos.saturating_add(advance), advance))
}

/// 현재 단에서 실제 소비한 재구성 본문 앞의 원본 프레임을 찾는다.
/// 합성 줄의 누적 vpos는 원본 쪽 좌표의 근거가 아니다. 개체나 이어받기
/// 조각을 건너뛰지 않고, 연속 본문만 같은 저장 프레임에 연결한다.
pub(in crate::renderer::typeset) fn stored_vpos_before_reconstructed_text(
    current_items: &[crate::renderer::pagination::PageItem],
    paragraphs: &[Paragraph],
    next_para_index: usize,
) -> Option<i32> {
    let mut expected = next_para_index.checked_sub(1)?;
    let mut reconstructed = false;
    for item in current_items.iter().rev() {
        let crate::renderer::pagination::PageItem::FullParagraph { para_index } = item else {
            return None;
        };
        if *para_index != expected {
            return None;
        }
        let para = paragraphs.get(*para_index)?;
        if !para.controls.is_empty()
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.column_type != crate::model::paragraph::ColumnBreakType::None
        {
            return None;
        }
        if para.source_line_seg_vertical_pos.is_none()
            && (para.line_segs.is_empty()
                || para
                    .line_segs
                    .iter()
                    .all(crate::renderer::typeset::is_synthetic_line_seg))
        {
            reconstructed = true;
            expected = expected.checked_sub(1)?;
            continue;
        }
        if !reconstructed
            || para.line_segs.iter().any(|line| {
                crate::renderer::typeset::is_synthetic_line_seg(line) || line.line_height <= 0
            })
        {
            return None;
        }
        let last = para.line_segs.last()?;
        return match &para.source_line_seg_vertical_pos {
            Some(source) if source.len() == para.line_segs.len() => source.last().copied(),
            Some(_) => None,
            None => Some(last.vertical_pos),
        };
    }
    None
}

/// 재조판 뒤 저장 빈 줄만 이어지면 옛 자동 쪽 경계를 복원하지 않는다.
/// 다만 실제 소비한 흐름 끝이 저장 경계와 일치하면 재조판 이력만으로
/// 그 경계를 버리지 않는다. 같은 쪽 소유는 기존 저장 끝/실제 흐름 대조로 확인한다.
/// 저장 본문/개체를 다시 소비한 경계는 그 저장 흐름의 소유다. 따라서 쪽에
/// 재조판 항목이 한 번 있었다는 사실을 쪽 전체의 무효 상태로 사용하지 않는다.
/// 명시적 쪽/단 나누기는 이 검사 이전의 entry 경로에서 처리한다.
pub(in crate::renderer::typeset) fn stored_page_boundary_invalidated_by_reflow(
    profile: crate::model::provenance::LayoutCompatibilityProfile,
    col_count: u16,
    current_items: &[crate::renderer::pagination::PageItem],
    paragraphs: &[Paragraph],
    para_idx: usize,
    current_height_px: f64,
    dpi: f64,
) -> bool {
    if col_count != 1 || !(profile.hwpx_stored_layout() || profile.hwp5_stored_pagination_layout())
    {
        return false;
    }
    // 빈 저장 줄도 실제 점유를 소유한다. 그 줄을 전량 소비한 끝이 저장
    // 흐름과 맞으면, 앞 재조판의 존재만으로 뒤 쪽 경계를 무효화하지 않는다.
    // 미편집 전체 문단만 확인하며 합성 줄이나 개체/이어받기를 기준으로 삼지 않는다.
    if !profile.session_edited()
        && current_items.last().is_some_and(|item| {
            let crate::renderer::pagination::PageItem::FullParagraph { para_index } = item else {
                return false;
            };
            paragraphs.get(*para_index).is_some_and(|para| {
                para.text.trim().is_empty()
                    && para.controls.is_empty()
                    && !para.stored_text_partition_is_dirty()
                    && !para.cell_format_vpos_dirty
                    && !para.line_segs.is_empty()
                    && para.line_segs.iter().all(|line| {
                        !crate::renderer::typeset::is_synthetic_line_seg(line)
                            && line.line_height > 0
                    })
                    && crate::renderer::typeset::stored_rewind_boundary_matches_current_flow(
                        paragraphs,
                        para_index + 1,
                        current_items,
                        current_height_px,
                        dpi,
                    )
            })
        })
    {
        return false;
    }
    for item in current_items.iter().rev() {
        use crate::renderer::pagination::PageItem;
        let para_index = match item {
            PageItem::FullParagraph { para_index }
            | PageItem::PartialParagraph { para_index, .. } => *para_index,
            // 개체 항목은 독립 배치 owner다. host의 합성 줄을 본문 재조판으로
            // 오인하지 않고, 이 owner 뒤의 저장 경계는 기존 개체 경로가 맡는다.
            _ => return false,
        };
        let Some(para) = paragraphs.get(para_index) else {
            return false;
        };
        if crate::renderer::para_has_no_stored_line_segs(para) {
            let boundary_matches_actual_flow = paragraphs.get(para_idx).is_some_and(|current| {
                !current.stored_text_partition_is_dirty()
                    && crate::renderer::typeset::stored_vpos_restarts_near_body_top(current)
                    && crate::renderer::typeset::stored_rewind_boundary_matches_current_flow(
                        paragraphs,
                        para_idx,
                        current_items,
                        current_height_px,
                        dpi,
                    )
            });
            return !boundary_matches_actual_flow;
        }
        // 저장 줄이 있는 글 문단은 앞의 재조판을 지우지 않는다. 그 저장 위치도 옛 높이만큼
        // 밀려 있으므로 같은 쪽의 저장 줄 없는 문단까지 거슬러 올라가 실제 흐름과 견준다
        // (문서 이슈 #991 4쪽: 저장 끝 924px, 실제 흐름 860px).
    }
    false
}

/// [#5801] 저장 사다리가 이 문단의 **문단 위 간격을 실제로 담고 있는가**.
///
/// `#2279 ①` 의 spacing 트림은 "저장 ladder 가 spacing 을 이미 반영한다"는 전제 위에 선다.
/// 그 게이트(`has_authoritative_seg`)는 lineseg 가 합성인지만 본다. 그런데 **합성이 아닌데도
/// 문단 위 간격을 안 담은** 사다리가 있다 — `156677324` 는 문단 간 delta 와 문단 내 줄
/// advance 가 똑같이 2240 HU 인데, 한글은 그 자리에 50.23px(≈ 줄간격 29.86 + 문단간격 20.4)
/// 를 그린다(한글 PDF 실측, rhwp 렌더 49.87px 과 일치).
///
/// 그런 사다리에 트림을 적용하면 typeset 이 쪽 채움을 문단마다 `sb` 만큼 짧게 세어, 1쪽 끝에서
/// 99px 짜리 착시가 생긴다(트림 합계 109.9px). 쪽이 다 찼는데 남았다고 보고 다음 문단을
/// 현재 쪽에 얹는다(#5755).
///
/// 판별은 데이터 안에 있다 — 앞 문단 마지막 줄 아래에서 이 문단 첫 줄까지의 **저장 간격**이
/// `줄 간격 + 문단 위 간격` 을 담고 있으면 권위 사다리, 줄 간격뿐이면 아니다.
pub(in crate::renderer::typeset) fn stored_ladder_encodes_spacing_before(
    paragraphs: &[Paragraph],
    para_idx: usize,
    spacing_before_px: f64,
    dpi: f64,
) -> bool {
    if spacing_before_px <= 0.5 {
        return true; // 담을 간격이 없다 — 판별 대상 아님.
    }
    let Some(para) = paragraphs.get(para_idx) else {
        return true;
    };
    let Some(first) = para.line_segs.first() else {
        return true;
    };
    let Some(prev) = para_idx
        .checked_sub(1)
        .and_then(|idx| paragraphs.get(idx))
        .filter(|prev| prev.controls.is_empty())
    else {
        return true; // 앞이 없거나 컨트롤 문단 — 사다리 비교가 성립하지 않는다.
    };
    let Some(prev_last) = prev.line_segs.last() else {
        return true;
    };
    // 합성(vpos 전부 0) 사다리는 이 판별의 대상이 아니다 — 기존 게이트가 처리한다.
    if first.vertical_pos == 0 || prev_last.vertical_pos == 0 {
        return true;
    }
    let stored_gap = first
        .vertical_pos
        .saturating_sub(prev_last.vertical_pos.saturating_add(prev_last.line_height));
    if stored_gap <= 0 {
        return true; // 쪽·단 경계 되감김 — 판별 불가.
    }
    // 비교 기준은 **같은 사다리 안의 줄 간 실제 delta** 다. 저장 `line_spacing` 필드를 쓰면
    // 문단 경계에서 줄 간격을 흡수한 사다리를 오탐한다(2990099·3249937 에서 +3·+1쪽 회귀).
    let intra_gap = stored_intra_line_gap(para).or_else(|| stored_intra_line_gap(prev));
    let Some(intra_gap) = intra_gap else {
        // [#6031] 한 줄짜리 문단 연속 구간 — 줄 간 delta 표본이 없다. 직전 문단
        // 마지막 줄의 저장 trailing ls 와 경계 gap 이 **정확히 일치**하면 사다리가
        // 경계를 줄바꿈처럼 적은 것(sb 미인코딩)이다 (3249937 p6: gap 1400 == ls
        // 1400, sb 1000 미반영 → 쪽-말미 2줄이 본문 밖 +40pt). ls 필드를 1차
        // 기준으로 쓰면 경계 흡수형 사다리를 오탐하지만(아래 주석, 2990099·
        // 3249937 +3·+1쪽 회귀), 표본 부재 시의 등가-일치 판별은 흡수형
        // (gap < ls)과 정상형(gap ≥ ls+sb) 어느 쪽에도 걸리지 않는다.
        // sb 하한 5px: 아주 작은 sb(예: hwp3-sample16 계보 285HU=3.8px)는 한글이
        // 저장 흐름을 신뢰하는 문서군과 겹친다(#2158 핀 64쪽 실측 — 누락 판정 시
        // 트림 철회 누적 +3.8px×282 경계로 65쪽 회귀). 여백 관통을 만드는 굵은
        // sb(6.7px+)만 누락 판정한다.
        // 추가 지문: 이 생성기 계열은 줄 피치를 lh·ls 에 양분해 적는다
        // (ls == lh, paraPr 160% 와도 모순 — 3249937 전 문단 1400/1400).
        // 정상 저장 사다리(ls < lh, hwp3-sample16 660/2000)는 한글이 저장
        // 흐름을 신뢰하는 문서군과 겹치므로 등가-일치만으로 누락 판정하지 않는다.
        if spacing_before_px > 5.0
            && prev_last.line_spacing == prev_last.line_height
            && prev_last.line_spacing > 0
            && (stored_gap - prev_last.line_spacing).abs() <= 2
            && hwpunit_to_px(prev_last.line_spacing, dpi) + spacing_before_px
                > hwpunit_to_px(stored_gap, dpi) + 0.5
        {
            return false;
        }
        return true; // 판별 불가 — 종전 보수 유지.
    };
    // 문단 경계 간격이 줄 간격과 같으면 사다리가 경계를 줄바꿈처럼 적은 것이다.
    hwpunit_to_px(stored_gap, dpi) + 0.5 >= hwpunit_to_px(intra_gap, dpi) + spacing_before_px
}

/// [#5801] 같은 문단 안에서 저장 사다리가 적은 줄 사이 실제 간격(HWPUNIT).
fn stored_intra_line_gap(para: &Paragraph) -> Option<i32> {
    para.line_segs.windows(2).find_map(|w| {
        let gap = w[1]
            .vertical_pos
            .saturating_sub(w[0].vertical_pos.saturating_add(w[0].line_height));
        (gap >= 0 && w[0].vertical_pos != 0).then_some(gap)
    })
}

/// [#2279 ①-3] spacing 트림의 복원 가능성 전방 판정.
///
/// 트림은 다음 authoritative(비합성 lineseg) anchor 에서 vpos-snap 이 좌표를
/// 복원한다는 전제다. 현 문단과 다음 anchor 사이에 합성/NO_LS 텍스트 문단이
/// 끼어 있으면 dirty 규칙(#2243 전방-스냅만)으로 복원이 차단되므로 트림하면
/// 그 spacing 이 흐름에서 소실된다 (36398700 pi6: 다음 anchor pi10 앞에
/// 합성 pi7~9 → −35.7px 소실 실측). 빈 호스트의 자리차지 표는 현재 흐름에서
/// 점유 상자를 확정하므로 저장 위치 복원을 보장하지 않는다. 다른 컨트롤은
/// 기존 재앵커 계약을 따른다. 탐색은 32문단 한도(초과 시 보수적으로 복원 불가).
pub(in crate::renderer::typeset) fn spacing_trim_restorable(
    paragraphs: &[Paragraph],
    para_idx: usize,
) -> bool {
    use crate::model::paragraph::LineSeg;
    for para in paragraphs.iter().skip(para_idx + 1).take(32) {
        if !para.controls.is_empty() {
            // 빈 호스트의 자리차지 표는 하나여도 현재 흐름에서 lane을 예약한다.
            // 저장 vpos의 높이 증거만으로 현재 쪽 원점 복원을 가정하면 안 된다.
            // 앞 문단의 줄간격을 보존해 예약과 실제 출력에 같은 원점을 전달한다.
            // 글 있는 호스트도 같다. 표 문단 경로는 저장 vpos 스냅을 하지 않으므로 앞 문단에서
            // 깎은 끝 줄간격이 돌아오지 않고, 표 앵커만 그만큼 위로 간다(07362 인쇄 151쪽
            // 「2) 지정 현황」 뒤 표 12px, 성북구 자원순환집행계획 168쪽 문단 1562 → 1563 의
            // [표 7-2] 7.2px). 한 줄 호스트도 포함한다 — 각주 적합 예약을 구분선 굵기 없이
            // 세면(#10087) #8891 PDF 124~126쪽의 이어지는 표 첫 조각도 이 간격을 보존한 채
            // 한/글 2020 Print 와 같게 나뉜다(raw 99.96·99.95·99.84%, 좁힌 규칙은 87·75·58%).
            // 문단 기준 어울림 표도 같은 표 문단 경로를 지난다(문서 #616 71쪽: 앞 문단 끝 줄간격
            // 720HU 를 깎으면 표가 9.6px 위로 가고, 102쪽은 600HU 만큼 8px 위로 간다).
            let flow_lane_tables = para.controls.iter().any(|control| {
                matches!(control, crate::model::control::Control::Table(table)
                    if crate::renderer::float_placement::is_para_topbottom_float(&table.common)
                        || (!table.common.treat_as_char
                            && matches!(table.common.text_wrap, crate::model::shape::TextWrap::Square)
                            && matches!(table.common.vert_rel_to, crate::model::shape::VertRelTo::Para)))
            });
            // 글자처럼 취급한 표 하나가 유일한 저장 줄을 소유한 host 도 같다 — 표 문단 경로는
            // 제목 쪽이 아니면 스냅하지 않아 앞 문단의 끝 줄간격이 흐름에서 사라지고, 그 뒤 lazy
            // 원점이 그만큼 어긋나 뒤 자리차지 표 앵커가 위로 간다(성북구 자원순환집행계획
            // 41쪽: 문단 386 끝 줄간격 16px 트림 → [표 2-15] 가 한/글 2020 Print 보다 10px 위).
            // 표 앞에 공백 줄이 하나 더 있는 host 도 표 문단 경로를 타므로 스냅하지 않는다
            // (민군기술협력 서식 37 3쪽: 공백 줄 + 표 줄, 앞 문단 끝 줄간격 10.4px).
            // 표 줄 뒤에 빈 줄이 오는 host 는 저장 자리로 돌아오므로 해당하지 않는다(성북구
            // 자원순환집행계획 48쪽: 표 줄 + 빈 줄).
            let sole_tac_table_line = (1..=2).contains(&para.line_segs.len())
                && (para.line_segs.len() == 1
                    || crate::renderer::layout::control_line_seg_index(para, 0) == Some(1))
                && !super::super::para_has_non_whitespace_text(para)
                && para.controls.iter().all(|control| {
                    matches!(control, crate::model::control::Control::Table(table)
                        if table.common.treat_as_char)
                });
            return !flow_lane_tables && !sole_tac_table_line;
        }
        match para.line_segs.first() {
            Some(seg) if seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 => {
                return true; // authoritative anchor 도달 — 복원 가능
            }
            _ => {
                if !para.text.is_empty() {
                    return false; // 합성/NO_LS 텍스트 문단이 먼저 — 복원 불가
                }
                // 빈 문단은 계속 탐색
            }
        }
    }
    false
}

/// [#7196] 다음 문단 경계가 `#6031` 철회(dirty)에 걸려 트림 복원이 막히는가.
///
/// `#2279 ①` 트림은 다음 저장 anchor 의 vpos-snap 이 좌표를 되돌린다는 전제인데,
/// HWPX 저장 레이아웃에서 다음 문단이 굵은 문단 위 간격(> 5px)을 가졌고 그 경계의 저장
/// 사다리가 그 간격을 담지 않았으면(`stored_ladder_encodes_spacing_before` 거짓) `#6031` 이
/// 그 스냅을 되돌리고 사다리를 dirty 로 만든다. 그러면 이 문단에서 깎은 문단 위 간격과
/// 끝 줄 간격이 영영 복원되지 않아 조판이 렌더보다 짧게 센다 — 156760012 10쪽 첫 문단
/// pi=66: 트림 52.3px(sb 26.7 + ls 25.6) 미복원, 쪽 말미 표가 본문 바닥 +18.3px 넘침.
/// 판정식·게이트(`hwpx_stored_layout`, `!hwp3_layout`, sb > 5px)는 `#6031` 과 같게 둔다.
pub(in crate::renderer::typeset) fn next_boundary_reverts_spacing_trim(
    hwpx_stored_non_hwp3: bool,
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    para_idx: usize,
    dpi: f64,
) -> bool {
    let next_idx = para_idx + 1;
    let Some(next) = paragraphs.get(next_idx) else {
        return false;
    };
    // `format_paragraph` 의 spacing_before 산출과 같은 축 — 저장 줄이 없는 텍스트 문단은 0.
    let spacing_before_px = if next.line_segs.is_empty() && !next.text.is_empty() {
        0.0
    } else {
        styles
            .para_styles
            .get(next.para_shape_id as usize)
            .map(|style| style.spacing_before)
            .unwrap_or(0.0)
    };
    if paragraphs.get(para_idx).is_some_and(|previous| {
        crate::renderer::height_cursor::paragraph_origin_rewinds(previous, next)
            || crate::renderer::height_cursor::rebuilt_ladder_omits_spacing_before(
                previous,
                next,
                spacing_before_px,
                dpi,
            )
            // [#7874] 저장 위치가 이 문단의 아래 간격만 뺐으면 다음 스냅은 끝 줄간격만
            // 되돌리고 아래 간격은 되돌리지 않는다 — 배치처럼 전체 높이로 전진한다.
            || crate::renderer::height_cursor::stored_ladder_omits_spacing_after(
                previous,
                next,
                styles
                    .para_styles
                    .get(previous.para_shape_id as usize)
                    .map_or(0.0, |style| style.spacing_after),
                spacing_before_px,
                dpi,
            )
    }) {
        return true;
    }
    if !hwpx_stored_non_hwp3 {
        return false;
    }
    spacing_before_px > 5.0
        && !stored_ladder_encodes_spacing_before(paragraphs, next_idx, spacing_before_px, dpi)
}
