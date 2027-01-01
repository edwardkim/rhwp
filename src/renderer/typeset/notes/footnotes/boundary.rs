//! 저장 각주 줄의 소유·분할·본문 충돌 Query. 입력의 기존 유효성 조건을 유지한다.

use crate::renderer::typeset::notes::footnotes::measure::composed_footnote_content_height;
use crate::renderer::typeset::{
    compose_paragraph, hwpunit_to_px, is_synthetic_line_seg, para_has_visible_text,
    ColumnBreakType, Control, Footnote, FootnoteFragment, FootnoteSource, FormattedParagraph,
    PageItem, Paragraph, TypesetState,
};

/// native HWP5의 두 줄짜리 단일 각주를 물리 페이지 경계에서 연속 fragment로 나눈다.
///
/// 한컴은 본문 `LINE_SEG` reset 앞의 첫 줄은 해당 page의 separator 아래에 두고,
/// 둘째 줄만 다음 쪽의 하단 각주 영역에 둔다. 각 물리 쪽은 구분선을
/// 표시하되 번호는 첫 조각에만 둔다. 일반 각주는 원자적으로 유지한다.
pub(in crate::renderer::typeset) fn native_hwp5_two_line_footnote_fragments(
    footnote: &Footnote,
) -> Option<(FootnoteFragment, FootnoteFragment)> {
    if footnote.paragraphs.len() != 1 {
        return None;
    }
    let composed = crate::renderer::composer::compose_paragraph(&footnote.paragraphs[0]);
    (composed.lines.len() == 2).then_some((
        FootnoteFragment {
            start_line: 0,
            end_line: 1,
            draw_separator: true,
            draw_number: true,
            refold: None,
        },
        FootnoteFragment {
            start_line: 1,
            end_line: 2,
            draw_separator: true,
            draw_number: false,
            refold: None,
        },
    ))
}

pub(in crate::renderer::typeset) fn native_hwp5_footnote_fragment_height(
    footnote: &Footnote,
    fragment: FootnoteFragment,
    dpi: f64,
) -> f64 {
    let Some(paragraph) = footnote.paragraphs.first() else {
        return 0.0;
    };
    let composed = crate::renderer::composer::compose_paragraph(paragraph);
    composed.lines
        [fragment.start_line.min(composed.lines.len())..fragment.end_line.min(composed.lines.len())]
        .iter()
        .map(|line| hwpunit_to_px(line.line_height, dpi))
        .sum()
}

/// native HWP5 각주의 저장 line reset을 physical footnote fragment로 보존한다.
///
/// p728의 note 77처럼 셀 marker는 첫 table fragment에 있고 각주 문단의 세 번째
/// stored line이 `vpos=0`으로 다시 시작할 수 있다. 한컴 PDF는 reset 앞 두 줄을
/// marker page에, 뒤 두 줄을 다음 table fragment page에 둔다. queue가 note 전체를
/// 원자적으로 넘기면 첫 page에서 note number가 사라지고 다음 page body와 각주가
/// 겹친다. 같은 저장 계약은 본문 marker가 물리 page 경계를 넘는 p129의 note 176에도
/// 적용된다. generic wrap/capacity 추측이 아니라 stored line count와 reset이 composer
/// line count에 정확히 대응하는 경우만 인정한다.
pub(in crate::renderer::typeset) fn native_hwp5_footnote_reset_fragments(
    footnote: &Footnote,
    dpi: f64,
) -> Option<NativeHwp5FootnoteFragmentSplit> {
    let mut flat_lines = Vec::new();
    let mut split_line = None;
    let mut force_next_page = false;
    // 여러 문단이 하나의 각주 좌표 사다리를 이어갈 때는 문단 사이의 원점
    // 재시작도 같은 물리 컷이다. 문단마다 0을 적는 writer-local 입력과 구분해
    // 전체 사다리의 정확한 줄 높이/간격 전진과 한 번의 재시작을 먼저 확인한다.
    let source_lines: Vec<_> = footnote
        .paragraphs
        .iter()
        .flat_map(|para| &para.line_segs)
        .collect();
    let cross_paragraph_reset = (|| {
        if source_lines.first()?.vertical_pos != 0
            || source_lines
                .iter()
                .any(|line| is_synthetic_line_seg(line) || line.line_height <= 0)
        {
            return None;
        }
        let mut restart = None;
        let mut paragraph_boundary = 0;
        let boundaries: Vec<_> = footnote
            .paragraphs
            .iter()
            .map(|para| {
                paragraph_boundary += para.line_segs.len();
                paragraph_boundary
            })
            .collect();
        let later_paragraph_continues = |from: usize| {
            boundaries
                .iter()
                .filter(|boundary| **boundary > from)
                .filter_map(|boundary| source_lines.get(*boundary))
                .any(|line| line.vertical_pos > 0)
        };
        for (index, pair) in source_lines.windows(2).enumerate() {
            let expected = i64::from(pair[0].vertical_pos)
                + i64::from(pair[0].line_height)
                + i64::from(pair[0].line_spacing.max(0));
            if i64::from(pair[1].vertical_pos) == expected {
                continue;
            }
            // 첫 문단이 한 줄이면 재시작 앞 줄도 원점 0이다. 그때는 뒤 문단이 앞 문단의 줄 끝에서
            // 이어져 문단마다 0을 적는 입력이 아님을 보여야 한다(문서 이슈 #556 117~118쪽:
            // 0 | 0, 6419 = 표 줄 5819 + 600).
            if (pair[0].vertical_pos > 0 || later_paragraph_continues(index + 1))
                && pair[1].vertical_pos == 0
                && boundaries.contains(&(index + 1))
                && restart.is_none()
            {
                restart = Some(index + 1);
            } else {
                return None;
            }
        }
        restart
    })();
    for paragraph in &footnote.paragraphs {
        let composed = crate::renderer::composer::compose_paragraph(paragraph);
        // source LINE_SEG가 composer line과 일대일로 남아 있는 경우만 reset을
        // physical owner 신호로 쓴다. 재flow/합성 line은 capacity heuristic으로
        // 오인하지 않고 기존 원자 queue를 유지한다.
        if composed.lines.is_empty() || composed.lines.len() != paragraph.line_segs.len() {
            return None;
        }
        let base = flat_lines.len();
        for (index, line) in composed.lines.iter().enumerate() {
            flat_lines.push((
                hwpunit_to_px(line.line_height, dpi),
                hwpunit_to_px(line.line_spacing, dpi),
            ));
            if index == 0 && cross_paragraph_reset == Some(base) {
                if split_line.replace(base).is_some() {
                    return None;
                }
                force_next_page = true;
            }
            if index == 0 {
                continue;
            }
            let previous = &paragraph.line_segs[index - 1];
            let next = &paragraph.line_segs[index];
            let regular_reset = previous.vertical_pos > 0 && next.vertical_pos == 0;
            let repeated_page_top =
                index == 1 && previous.vertical_pos == 0 && next.vertical_pos == 0;
            if !is_synthetic_line_seg(previous)
                && !is_synthetic_line_seg(next)
                && (regular_reset || repeated_page_top)
            {
                if split_line.replace(base + index).is_some() {
                    return None;
                }
                force_next_page = repeated_page_top;
            }
        }
    }
    let line_count = flat_lines.len();
    let split_line = split_line?;
    if split_line == 0 || split_line >= line_count {
        return None;
    }

    let prefix = FootnoteFragment {
        start_line: 0,
        end_line: split_line,
        draw_separator: true,
        draw_number: true,
        refold: None,
    };
    let suffix = FootnoteFragment {
        start_line: split_line,
        end_line: line_count,
        draw_separator: true,
        draw_number: false,
        refold: None,
    };
    let fragment_height = |fragment: FootnoteFragment| {
        flat_lines[fragment.start_line..fragment.end_line]
            .iter()
            .enumerate()
            .map(|(index, (line_height, line_spacing))| {
                *line_height
                    + if index + 1 < fragment.end_line - fragment.start_line {
                        *line_spacing
                    } else {
                        0.0
                    }
            })
            .sum()
    };
    Some(NativeHwp5FootnoteFragmentSplit {
        prefix_height: fragment_height(prefix),
        suffix_height: fragment_height(suffix),
        prefix,
        suffix,
        force_next_page,
    })
}

/// 저장된 본문·각주 경계는 같은 물리 소유 계약을 사용한다.
/// 미편집 단일 단 입력 외에는 HWPX의 문단 내부 작성 좌표를 제외한다.
/// 각 조회는 실제 비합성 줄 경계와 해당 표시 위치·각주 가용 공간을
/// 추가로 확인한다.
fn stored_body_note_pagination(st: &TypesetState) -> bool {
    st.profile.hwp5_stored_pagination_layout()
        || (st.profile.hwpx_stored_layout() && !st.profile.session_edited() && st.col_count == 1)
}

/// native HWP5 본문 각주 marker 뒤에서 현재 쪽의 `PartialParagraph`가 시작하는
/// stored reset을 찾는다.
///
/// control 순회는 문단 전체의 pagination이 끝난 뒤 실행된다. 따라서 marker가 이전
/// 완료 page에 있고 같은 문단의 reset tail이 current page에 있으면, 현재 item은
/// `start_line > marker_line`인 PartialParagraph다. 임의의 줄 되감김을 각주 owner로
/// 오인하지 않도록 단일 Footnote control, 정확한 `vpos > 0 -> 0` 경계로 한정한다.
pub(in crate::renderer::typeset) fn native_hwp5_body_footnote_tail_reset(
    st: &TypesetState,
    para_idx: usize,
    para: &Paragraph,
    ctrl_idx: usize,
) -> Option<(usize, usize)> {
    if !stored_body_note_pagination(st)
        || st.col_count != 1
        // 여러 각주가 있는 문단도 각 표시가 든 저장 글줄로 소유를 결정한다.
        // 표·그림 등 다른 흐름 개체가 섞인 문단은 이 본문 경로에서 제외한다.
        || para.controls.iter().any(|control| !matches!(control, Control::Footnote(_)))
        || !matches!(para.controls.get(ctrl_idx), Some(Control::Footnote(_)))
        || !para_has_visible_text(para)
    {
        return None;
    }

    let control_pos = *para.control_text_positions().get(ctrl_idx)?;
    let marker_line = para
        .line_segs
        .iter()
        .enumerate()
        .rev()
        .find(|(_, line)| !is_synthetic_line_seg(line) && line.text_start as usize <= control_pos)?
        .0;
    let reset_line = st.current_items.iter().rev().find_map(|item| match item {
        PageItem::PartialParagraph {
            para_index,
            start_line,
            ..
        } if *para_index == para_idx && *start_line > marker_line => Some(*start_line),
        _ => None,
    })?;
    let previous = para.line_segs.get(reset_line.checked_sub(1)?)?;
    let next = para.line_segs.get(reset_line)?;
    (!is_synthetic_line_seg(previous)
        && !is_synthetic_line_seg(next)
        && previous.vertical_pos > 0
        && next.vertical_pos == 0)
        .then_some((marker_line, reset_line))
}

pub(in crate::renderer::typeset) fn native_hwp5_first_footnote_overlap_break_line(
    st: &TypesetState,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    dpi: f64,
) -> Option<NativeHwp5FootnoteBreak> {
    let line_count = fmt.line_heights.len();
    if !stored_body_note_pagination(st)
        || !st.is_first_footnote_on_page
        || st.current_footnote_height > 0.0
        || line_count < 2
        || para.line_segs.len() < line_count
        || !para_has_visible_text(para)
    {
        return None;
    }

    let footnotes: Vec<&Footnote> = para
        .controls
        .iter()
        .filter_map(|control| match control {
            Control::Footnote(footnote) => Some(footnote.as_ref()),
            _ => None,
        })
        .collect();
    if footnotes.len() != 1 || footnotes.len() != para.controls.len() {
        return None;
    }
    let footnote_control_index = para
        .controls
        .iter()
        .position(|control| matches!(control, Control::Footnote(_)))?;
    let footnote_control_pos = *para.control_text_positions().get(footnote_control_index)?;

    let two_line_footnote_fragment = native_hwp5_two_line_footnote_fragments(footnotes[0]);
    let mut footnote_height = st.footnote_separator_overhead;
    for (para_idx, note_para) in footnotes[0].paragraphs.iter().enumerate() {
        let composed = crate::renderer::composer::compose_paragraph(note_para);
        if composed.lines.is_empty() {
            footnote_height += hwpunit_to_px(400, dpi);
            continue;
        }
        let note_last_para = para_idx + 1 == footnotes[0].paragraphs.len();
        for (line_idx, line) in composed.lines.iter().enumerate() {
            footnote_height += hwpunit_to_px(line.line_height, dpi);
            if !(note_last_para && line_idx + 1 == composed.lines.len()) {
                footnote_height += hwpunit_to_px(line.line_spacing, dpi);
            }
        }
    }

    let footnote_top = st.layout.body_area.height - footnote_height;
    let projected_available = (st.base_available_height()
        - footnote_height.max(0.0)
        - st.current_zone_y_offset
        - st.current_bottom_fixed_exclusion)
        .max(0.0);
    let page_vpos_base = st.vpos_page_base.or(st.vpos_lazy_base).unwrap_or(0);
    para.line_segs[..line_count]
        .windows(2)
        .enumerate()
        .find_map(|(prev_idx, pair)| {
            let (prev, next) = (&pair[0], &pair[1]);
            if is_synthetic_line_seg(prev)
                || is_synthetic_line_seg(next)
                || prev.vertical_pos <= page_vpos_base
                || next.vertical_pos != 0
            {
                return None;
            }

            let visible_bottom =
                hwpunit_to_px(prev.vertical_pos - page_vpos_base + prev.line_height, dpi);
            let trailing_bottom = hwpunit_to_px(
                prev.vertical_pos - page_vpos_base
                    + prev.line_height.saturating_add(prev.line_spacing),
                dpi,
            );
            let trailing_spacing_only_overlap =
                visible_bottom <= footnote_top + 0.5 && trailing_bottom > footnote_top + 0.5;
            // 두 줄 각주는 첫 줄만 현재 page에 남겨야 한다. 저장 본문 줄 자체가 full-note
            // top을 넘고(단순 trailing-spacing 침범과 구별), 각주 marker가 그 reset 직전
            // 본문 줄 안에 있을 때만 두 번째 각주 줄을 다음 page로 보낸다. full note를
            // 원자 배치하면 p31처럼 separator·본문이 겹친다.
            let first_line_footnote_fragment_overlap = two_line_footnote_fragment.is_some()
                && visible_bottom > footnote_top + 0.5
                && trailing_bottom > footnote_top + 0.5
                && (prev.text_start as usize..next.text_start as usize)
                    .contains(&footnote_control_pos);
            // 첫 각주의 marker가 reset보다 앞선 prefix에 있고, renderer와 같은 flow
            // advance에서 reset 직전 줄만 projected FootnoteArea+safety 안에 들어가면
            // 저장 reset은 실제 physical page 경계다. marker를 reset 직전 한 줄로
            // 제한하면 정책연구 p120처럼 marker(line 1)와 reset(line 4) 사이에 본문이
            // 있는 정상 형상을 놓친다.
            let marker_before_reset = footnote_control_pos < next.text_start as usize;
            let flow_prev_top =
                st.current_height + fmt.spacing_before + fmt.line_advances_sum(0..prev_idx);
            let flow_prev_bottom = flow_prev_top + fmt.line_heights[prev_idx];
            let flow_next_bottom =
                flow_prev_top + fmt.line_advance(prev_idx) + fmt.line_heights[prev_idx + 1];
            let projected_boundary_overlap = marker_before_reset
                && flow_prev_bottom <= projected_available + 0.5
                && flow_next_bottom > projected_available + 0.5;
            (trailing_spacing_only_overlap
                || first_line_footnote_fragment_overlap
                || projected_boundary_overlap)
                .then_some(NativeHwp5FootnoteBreak {
                    body_break_line: prev_idx + 1,
                    split_footnote: first_line_footnote_fragment_overlap,
                })
        })
}

/// native HWP5에서 문단 마지막 marker의 단일 각주가 다음 paragraph의 저장 reset을
/// 소유하는 매우 좁은 형상을 판정한다.
///
/// 보통 inline Footnote는 marker가 놓인 현재 physical page에 등록한다. 그러나 이
/// 형상에서는 본문 marker가 현재 page의 마지막 줄에 남고, **다음** paragraph가
/// `vpos=0`으로 새 page를 시작한다. 각주를 현재 page에 뒤늦게 예약하면 이미 배치한
/// 본문 하단이 FootnoteArea를 침범한다. 본문을 되감지 않고 note registration만
/// 다음 page로 넘겨 한컴의 physical owner를 보존한다.
///
/// 같은 paragraph 안 reset, 두 줄 각주 fragment, 기존 각주가 있는 page의 tail은
/// 각각 기존 보정 경로가 담당한다. 따라서 아래 조건을 모두 만족하는 경우에만 쓴다.
pub(in crate::renderer::typeset) fn native_hwp5_final_marker_footnote_uses_next_reset_page(
    st: &TypesetState,
    para_idx: usize,
    para: &Paragraph,
    paragraphs: &[Paragraph],
    ctrl_idx: usize,
    footnote: &Footnote,
    footnote_height: f64,
) -> bool {
    if !stored_body_note_pagination(st)
        || st.col_count != 1
        || para.controls.len() != 1
        || !matches!(para.controls.get(ctrl_idx), Some(Control::Footnote(_)))
        || !para_has_visible_text(para)
        || footnote.paragraphs.is_empty()
        || !matches!(
            st.current_items.last(),
            Some(PageItem::FullParagraph { para_index }) if *para_index == para_idx
        )
    {
        return false;
    }

    let control_pos = match para.control_text_positions().get(ctrl_idx) {
        Some(position) => *position,
        None => return false,
    };
    let last_visible_line = match para
        .line_segs
        .iter()
        .rposition(|line| !is_synthetic_line_seg(line))
    {
        Some(index) => index,
        None => return false,
    };
    let marker_line =
        match para.line_segs.iter().rposition(|line| {
            !is_synthetic_line_seg(line) && line.text_start as usize <= control_pos
        }) {
            Some(index) => index,
            None => return false,
        };
    if marker_line != last_visible_line {
        return false;
    }

    let Some(next_para) = paragraphs.get(para_idx + 1) else {
        return false;
    };
    // 쪽 머리의 빈 문단도 저장 vpos=0 이면 같은 다음 쪽 시작 증거다(심결제도 보고서 27쪽
    // pi=276 끝 참조 22): 다음 pi=277 은 빈 문단 vpos 0, 한/글 2024 Print 는 22) 를 28쪽에 둔다).
    // 개체만 든 문단은 그 개체의 배치 규칙이 쪽 시작을 정하므로 여기서 받지 않는다.
    if !(para_has_visible_text(next_para) || next_para.controls.is_empty())
        || !matches!(next_para.column_type, ColumnBreakType::None)
        || !next_para
            .line_segs
            .iter()
            .find(|line| !is_synthetic_line_seg(line))
            .is_some_and(|line| line.vertical_pos == 0)
    {
        return false;
    }

    // 마지막 참조 뒤의 저장 vpos=0은 다음 물리 쪽의 본문 시작을 나타낸다.
    // 각주의 줄 수와 관계없이 전체 예약 높이가 현재 본문과 함께 들어가는지 본다.
    // 각주 내부 재시작의 조각 소속은 호출자의 기존 분할 큐가 먼저 처리한다.
    //
    // 첫 각주뿐 아니라 기존 각주 뒤의 마지막 note도 같은 계약을 가질 수 있다. 예를
    // 들어 이 fixture의 p199에는 257)이 남고 258)의 marker는 p199 tail에 있지만,
    // p200의 첫 본문과 함께 footnote area를 시작한다. 258)을 p199에 더하면 p200의
    // `pi=2310` reset tail 여섯 줄이 footer 아래로 그려진다. 다음 문단의 explicit
    // page-top reset과 projected footnote collision을 둘 다 요구하므로, 일반 multi-note
    // owner를 이동시키지는 않는다.
    let projected_footnote_height = st.projected_footnote_height(footnote_height, 1);
    let projected_available = (st.base_available_height()
        - projected_footnote_height.max(0.0)
        - st.current_zone_y_offset
        - st.current_bottom_fixed_exclusion)
        .max(0.0);

    // 수용한 마지막 본문의 내용 끝과 다음 줄로의 흐름 끝은 별개다.
    // 후속 항목이 없는 같은 종료점에서만 fit/paint에 발행한 내용 끝을 공유한다.
    // 원시 LINE_SEG의 마지막 간격을 다시 빼면 재구성한 줄을 오인할 수 있으므로,
    // 수용 결과가 없으면 기존의 보수적인 흐름 끝 판정을 유지한다.
    let body_bottom = st
        .paragraph_fragment_content_bottoms
        .get(&(para_idx, para.line_segs.len()))
        .filter(|bounds| bounds.flow_end == st.current_height)
        .map_or(st.current_height, |bounds| bounds.content_bottom);
    body_bottom > projected_available + 0.5
}

/// 현재 page의 일반 Body 각주를 layout과 같은 composed line metric으로 재측정한다.
///
/// 일반 pagination의 `current_footnote_height`는 빠른 stored-LineSeg 추정이다. 긴 URL이나
/// 여러 각주가 있는 HWP5 page에서는 실제 FootnoteArea보다 작을 수 있다. 그 차이를 전역 예약값으로
/// 바꾸면 과페이지화 회귀가 생기므로, reset tail의 physical collision 판정에만 이 exact metric을 쓴다.
/// 본문 각주의 저장 분할 계획과 일치하는 조각은 예약 때 확정한 같은 높이를 사용한다.
/// 셀·글상자 출처와 알 수 없는 조각은 별도 소유 계약이므로 이 경로에서 재측정하지 않는다.
pub(in crate::renderer::typeset) fn native_hwp5_existing_body_footnote_area_height(
    st: &TypesetState,
    paragraphs: &[Paragraph],
    note_measure: &super::measure::BodyFootnoteMeasure<'_>,
) -> Option<f64> {
    let dpi = note_measure.engine.dpi;
    let footnotes = &st.pages.last()?.footnotes;
    if footnotes.is_empty() {
        return None;
    }

    let mut total = st.footnote_separator_overhead;
    for (footnote_idx, footnote_ref) in footnotes.iter().enumerate() {
        let FootnoteSource::Body {
            para_index,
            control_index,
        } = &footnote_ref.source
        else {
            return None;
        };
        let Control::Footnote(footnote) = paragraphs
            .get(*para_index)
            .and_then(|para| para.controls.get(*control_index))?
        else {
            return None;
        };

        total += if let Some(height) =
            note_measure.block_content_height(st, footnote, footnote_ref.fragment)
        {
            height
        } else if let Some(fragment) = footnote_ref.fragment {
            // 저장 reset으로 확정한 조각의 줄 범위·번호·구분선까지 일치해야
            // 예약과 충돌 판정이 같은 각주 공간을 소비한다.
            if let Some(split) = native_hwp5_footnote_reset_fragments(footnote, dpi) {
                if fragment == split.prefix {
                    split.prefix_height
                } else if fragment == split.suffix {
                    split.suffix_height
                } else {
                    return None;
                }
            } else if native_hwp5_two_line_footnote_fragments(footnote)
                .is_some_and(|(prefix, suffix)| fragment == prefix || fragment == suffix)
            {
                native_hwp5_footnote_fragment_height(footnote, fragment, dpi)
            } else {
                return None;
            }
        } else {
            composed_footnote_content_height(footnote, dpi)
        };
        if footnote_idx + 1 < footnotes.len() {
            total += st.footnote_between_notes_margin;
        }
    }
    Some(total)
}

/// 이미 예약된 각주 영역을 침범하는 안정된 저장 본문의 reset 꼬리를 찾는다.
///
/// HWP/HWPX는 한 문단의 뒤쪽 줄을 다음 물리 쪽에 두면서 `vpos=0`으로 저장한다.
/// 기존 각주가 있는 page에서 이 신호를 전역으로 따르면 과분할될 수 있으므로, source 좌표가
/// 현재 flow와 맞고 reset 직전 줄은 FootnoteArea 위에 끝나며 다음 줄만 실제 각주 경계를
/// 침범하는 경우에만 허용한다. 이 조건은 p43의 pi=512처럼 body tail이 separator/첫 각주를
/// 덮는 경우를 고치되, 일반적인 paragraph reset은 건드리지 않는다.
#[derive(Clone, Copy)]
pub(in crate::renderer::typeset) struct NativeHwp5FootnoteBodyBoundary {
    pub(in crate::renderer::typeset) break_line: usize,
    pub(in crate::renderer::typeset) footnote_area_height: f64,
}

pub(in crate::renderer::typeset) fn native_hwp5_existing_footnote_reset_boundary(
    st: &TypesetState,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    paragraphs: &[Paragraph],
    note_measure: &super::measure::BodyFootnoteMeasure<'_>,
) -> Option<NativeHwp5FootnoteBodyBoundary> {
    let dpi = note_measure.engine.dpi;
    if !stored_body_note_pagination(st)
        || st.col_count != 1
        || st.current_footnote_height <= 0.0
        || !para_has_visible_text(para)
        || para.line_segs.len() < fmt.line_heights.len()
    {
        return None;
    }

    let page_vpos_base = st.vpos_page_base.or(st.vpos_lazy_base).unwrap_or(0);
    let actual_footnote_height =
        native_hwp5_existing_body_footnote_area_height(st, paragraphs, note_measure)?;
    let control_positions = para.control_text_positions();
    let mut current_footnotes = Vec::with_capacity(para.controls.len());
    for (control_index, control) in para.controls.iter().enumerate() {
        let Control::Footnote(footnote) = control else {
            // 표·그림 등 다른 inline control의 owner 계약과 섞지 않는다.
            return None;
        };
        current_footnotes.push((*control_positions.get(control_index)?, footnote.as_ref()));
    }
    const FLOW_SOURCE_TOLERANCE_PX: f64 = 2.0;
    const FOOTNOTE_BOUNDARY_TOLERANCE_PX: f64 = 0.5;

    para.line_segs[..fmt.line_heights.len()]
        .windows(2)
        .enumerate()
        .find_map(|(prev_idx, pair)| {
            let (prev, next) = (&pair[0], &pair[1]);
            let next_idx = prev_idx + 1;
            if is_synthetic_line_seg(prev)
                || is_synthetic_line_seg(next)
                || prev.vertical_pos <= page_vpos_base
                || next.vertical_pos != 0
            {
                return None;
            }

            let source_prev_top = hwpunit_to_px(prev.vertical_pos - page_vpos_base, dpi);
            let flow_prev_top =
                st.current_height + fmt.spacing_before + fmt.line_advances_sum(0..prev_idx);
            if (source_prev_top - flow_prev_top).abs() > FLOW_SOURCE_TOLERANCE_PX {
                return None;
            }

            // 현재 문단의 각주는 본문을 배치한 뒤 등록된다. 재시작보다 앞의 참조는
            // 직전 줄에 있지 않아도 현재 쪽의 각주 영역을 점유한다. 이 경계 앞의
            // 참조만 실제 구성 높이로 투영하고 뒤쪽 참조는 다음 조각에 남긴다.
            let next_text_start = next.text_start as usize;
            let projected_current_notes: Vec<&Footnote> = current_footnotes
                .iter()
                .filter(|(position, _)| *position < next_text_start)
                .map(|(_, footnote)| *footnote)
                .collect();
            let notes_margin =
                projected_current_notes.len() as f64 * st.footnote_between_notes_margin;
            let projected_footnote_height = actual_footnote_height
                + notes_margin
                + projected_current_notes
                    .iter()
                    .map(|footnote| {
                        // 본문 경계 앞의 표시는 같은 각주 원장의 앞조각만 예약한다.
                        // 실제 등록도 이 저장 컷을 쓰므로 뒤조각의 공간을 중복 차감하지 않는다.
                        native_hwp5_footnote_reset_fragments(footnote, dpi)
                            .map(|split| split.prefix_height)
                            .unwrap_or_else(|| note_measure.content_height(st, footnote))
                    })
                    .sum::<f64>();
            let footnote_top = (st.layout.body_area.height - projected_footnote_height).max(0.0);
            // 한/글은 앵커 줄의 각주를 줄 단위로 다음 쪽에 잇는다(issue1937 44쪽 44) 마지막
            // 줄이 45쪽). 앵커 줄은 새 각주의 첫 줄과 함께 들어가면 이 쪽에 남는다.
            let anchored_footnote_top = projected_current_notes
                .last()
                .map(|last| {
                    let leading: f64 = projected_current_notes[..projected_current_notes.len() - 1]
                        .iter()
                        .map(|footnote| note_measure.content_height(st, footnote))
                        .sum();
                    (st.layout.body_area.height
                        - (actual_footnote_height
                            + notes_margin
                            + leading
                            + note_measure.first_line_content_height(st, last)))
                        .max(0.0)
                })
                .unwrap_or(footnote_top);
            let flow_prev_bottom = flow_prev_top + fmt.line_heights[prev_idx];
            let flow_next_bottom =
                flow_prev_top + fmt.line_advance(prev_idx) + fmt.line_heights[next_idx];
            if std::env::var("RHWP_DIAG_SPLIT_BUDGET").is_ok() {
                eprintln!(
                    "DIAG_FN_RESET_OVERLAP line={next_idx} prev_bottom={flow_prev_bottom:.1} next_bottom={flow_next_bottom:.1} top={footnote_top:.1} anchored_top={anchored_footnote_top:.1} existing={actual_footnote_height:.1} current_notes={}",
                    projected_current_notes.len()
                );
            }
            (flow_prev_bottom <= anchored_footnote_top + FOOTNOTE_BOUNDARY_TOLERANCE_PX
                && flow_next_bottom > footnote_top + FOOTNOTE_BOUNDARY_TOLERANCE_PX)
                .then_some(NativeHwp5FootnoteBodyBoundary {
                    break_line: next_idx,
                    footnote_area_height: projected_footnote_height,
                })
        })
}
/// RowBreak 표가 쪽 경계를 넘을 때 순서대로 배치할 셀 각주.
///
/// 일반 표는 표 조판 뒤 한 페이지에 모아 등록하는 기존 계약을 유지한다. 표 본체와
/// 모든 각주가 새 쪽 하나에는 들어가지만 현재 잔여에는 전부 들어가지 않는 작은
/// RowBreak 표만 이 정보를 이용해 fragment별 각주 예약을 늦춘다.
#[derive(Debug, Clone, Copy)]
pub(in crate::renderer::typeset) struct NativeHwp5FootnoteFragmentSplit {
    pub(in crate::renderer::typeset) prefix: FootnoteFragment,
    pub(in crate::renderer::typeset) prefix_height: f64,
    pub(in crate::renderer::typeset) suffix: FootnoteFragment,
    pub(in crate::renderer::typeset) suffix_height: f64,
    /// 첫 두 stored line이 모두 `vpos=0`인 명시적 다음 physical page 시작.
    pub(in crate::renderer::typeset) force_next_page: bool,
}
crate::storage::clone_copy!(NativeHwp5FootnoteFragmentSplit);

/// 실제 각주 영역과 겹치는 native HWP5 본문 문단의 저장 reset을 찾는다.
///
/// HWP5는 본문 마지막 줄과 다음 physical page의 첫 줄을 하나의 paragraph
/// `LINE_SEG`에 넣고, 뒤쪽 줄의 `vpos=0`으로 경계를 표시할 수 있다. 보통 reset을
/// 전역으로 따르는 것은 과분할을 일으킨다. 다만 현재 페이지의 **첫** 각주가 이 문단에
/// 있고, reset 직전 줄의 trailing line-spacing이 실제 각주 영역을 침범할 때는 그
/// 경계를 무시하면 renderer가 뒤쪽 줄을 각주 위에 계속 쌓는다.
///
/// 각주 본문은 stored LineSeg가 아니라 renderer와 같은 composer 결과로 재서, 긴 각주의
/// wrap/line-spacing을 포함한다. 이미 다른 각주가 있는 page는 ownership과 누적 높이가
/// 별도 경로이므로 이 좁은 보정의 대상이 아니다.
#[derive(Debug, Clone, Copy)]
pub(in crate::renderer::typeset) struct NativeHwp5FootnoteBreak {
    pub(in crate::renderer::typeset) body_break_line: usize,
    pub(in crate::renderer::typeset) split_footnote: bool,
}
