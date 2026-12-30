//! 전체 문단의 항목 순서와 분할 문단의 항목/전진 높이를 판정한다. 상태 변경은 하지 않는다.

use super::metrics::FormattedParagraph;
use super::split::SplitBoundary;
use crate::model::{control::Control, paragraph::Paragraph};
use crate::renderer::float_placement::empty_offset_float_deferred_text_ladder_hu;
use crate::renderer::pagination::PageItem;

/// 기존 컷으로 만든 항목과 그 항목의 흐름 전진량. state는 다시 측정하지 않고 적용한다.
pub(in crate::renderer::typeset) struct ParagraphFragment {
    pub item: PageItem,
    pub height: f64,
    /// 줄·문단 뒤 간격을 제외한 점유 높이. 일반 분할의 확정 메트릭에서 생산한다.
    pub content_height: Option<f64>,
    /// 이 조각의 내용 높이를 만든 구성 결과의 끝 줄간격.
    pub last_line_spacing: Option<f64>,
}

/// None이면 아직 아무 항목도 배치하지 않았으며 다음 단/쪽에서 같은 시작 줄을 재시도한다.
/// fit에 쓴 cumulative와 실제 전진 높이를 혼합하지 않는다.
///
/// `carried_notes_hold_body` 는 본문 항목이 없는 쪽에서 앞 쪽부터 이어받은 각주가 본문
/// 자리를 차지해 이 조각이 들어가지 않는 경우다. 빈 쪽의 진행 보장(첫 줄은 넘쳐도 둔다)은
/// 쪽 자체가 모자랄 때의 규칙이므로 여기에는 적용하지 않고 다음 쪽으로 넘긴다.
#[allow(clippy::too_many_arguments)]
pub(in crate::renderer::typeset) fn plan_fragment(
    fmt: &FormattedParagraph,
    para_idx: usize,
    cursor_line: usize,
    line_count: usize,
    sp_b: f64,
    avail_for_lines: f64,
    boundary: SplitBoundary,
    used_saved_tail_vpos_fit: bool,
    require_full_advance: bool,
    current_items: &[PageItem],
    carried_notes_hold_body: bool,
) -> Option<ParagraphFragment> {
    let SplitBoundary {
        end_line,
        cumulative,
    } = boundary;
    // 줄 훑기와 같이 마지막 줄 뒤 줄간격은 빼고 잰다. 들어가는 조각까지 밀면
    // 이어받은 각주를 먼저 둔 다음 단의 본문이 통째로 다음 쪽으로 간다.
    let trailing_spacing = end_line
        .checked_sub(1)
        .and_then(|line| fmt.line_spacings.get(line))
        .copied()
        .unwrap_or(0.0);
    if carried_notes_hold_body && cumulative - trailing_spacing > avail_for_lines + 0.5 {
        return None;
    }
    let part_line_height = fmt.line_advances_sum(cursor_line..end_line);
    let part_sp_after = if end_line >= line_count {
        fmt.spacing_after
    } else {
        0.0
    };
    let part_height = sp_b + part_line_height + part_sp_after;

    // Whole-fit and its split retry consume the same closing flow contract.
    // A table's hard trailing reservation cannot disappear merely because
    // the retry emits the whole paragraph through the fragment planner.
    if require_full_advance
        && end_line >= line_count
        && cumulative + part_sp_after > avail_for_lines
        && !current_items.is_empty()
    {
        return None;
    }

    let item = if cursor_line == 0 && end_line >= line_count {
        // 전체가 배치됨 — overflow 재확인
        let prev_is_table = current_items.last().map_or(false, |item| {
            matches!(item, PageItem::Table { .. } | PageItem::PartialTable { .. })
        });
        let overflow_threshold = if prev_is_table {
            let trailing_ls = fmt
                .line_spacings
                .get(end_line.saturating_sub(1))
                .copied()
                .unwrap_or(0.0);
            cumulative - trailing_ls
        } else {
            cumulative
        };
        if overflow_threshold > avail_for_lines
            && !current_items.is_empty()
            && !used_saved_tail_vpos_fit
        {
            return None;
        }
        PageItem::FullParagraph {
            para_index: para_idx,
        }
    } else {
        PageItem::PartialParagraph {
            para_index: para_idx,
            start_line: cursor_line,
            end_line,
        }
    };
    let content_height = fmt.line_content_height(cursor_line..end_line, sp_b);
    Some(ParagraphFragment {
        item,
        height: part_height,
        content_height: Some(content_height),
        last_line_spacing: fmt.line_tail_spacing(end_line),
    })
}

/// 빈 host의 float 뒤 본문이 표 위 공간을 먼저 채우는 기존 순서를 판정한다.
pub(in crate::renderer::typeset) fn defer_preceding_float(
    current_items: &[PageItem],
    paragraphs: &[Paragraph],
    para_idx: usize,
    para: &Paragraph,
) -> bool {
    matches!(
        current_items.last(),
        Some(PageItem::Table {
            para_index: host_para_idx,
            control_index,
        }) if *host_para_idx + 1 == para_idx
            && paragraphs
                .get(*host_para_idx)
                .and_then(|host| host.controls.get(*control_index).map(|control| (host, control)))
                .is_some_and(|(host, control)| matches!(control, Control::Table(table)
                    if empty_offset_float_deferred_text_ladder_hu(host, table, para).is_some()))
    )
}

/// [#8859] `defer_preceding_float` 이 참일 때, 조판이 예약한 표 끝(현재 흐름)에서 실제 표
/// 아래끝까지의 거리(px). 조판은 빈 host 의 양수 오프셋 표를 host 줄 바로 뒤에 예약하므로
/// 그 차이는 `오프셋 − host 줄 전진` 이다.
pub(in crate::renderer::typeset) fn deferred_float_flow_floor(
    current_items: &[PageItem],
    paragraphs: &[Paragraph],
    para: &Paragraph,
    dpi: f64,
) -> Option<f64> {
    let Some(PageItem::Table {
        para_index,
        control_index,
    }) = current_items.last()
    else {
        return None;
    };
    let host = paragraphs.get(*para_index)?;
    let Control::Table(table) = host.controls.get(*control_index)? else {
        return None;
    };
    let (_, host_advance_hu) = empty_offset_float_deferred_text_ladder_hu(host, table, para)?;
    let offset_hu = crate::renderer::float_placement::signed_hwpunit(table.common.vertical_offset);
    Some(crate::renderer::hwpunit_to_px(
        offset_hu.saturating_sub(host_advance_hu).max(0),
        dpi,
    ))
}

/// 표를 host 앵커에서 오프셋만큼 내려 이미 확정한 경우의 `(본문 줄 원점, 표 아래끝)`(px).
/// 이때 현재 흐름이 곧 실제 표 아래끝이므로, 틈을 채운 본문은 표 아래에 줄을 더 만들지 않는다.
/// 표를 host 줄 바로 뒤에 예약한 경우는 `deferred_float_flow_floor` 가 맡는다.
pub(in crate::renderer::typeset) fn deferred_float_confirmed_span(
    st: &super::super::TypesetState,
    paragraphs: &[Paragraph],
    para: &Paragraph,
    dpi: f64,
) -> Option<(f64, f64)> {
    let Some(PageItem::Table {
        para_index,
        control_index,
    }) = st.current_items.last()
    else {
        return None;
    };
    let host = paragraphs.get(*para_index)?;
    let Control::Table(table) = host.controls.get(*control_index)? else {
        return None;
    };
    let (_, host_advance_hu) = empty_offset_float_deferred_text_ladder_hu(host, table, para)?;
    let placement = st
        .paragraph_float_placements
        .get(&(*para_index, *control_index))?;
    let offset = crate::renderer::hwpunit_to_px(
        crate::renderer::float_placement::signed_hwpunit(table.common.vertical_offset),
        dpi,
    );
    let one_hu = dpi / 7200.0;
    (placement.table_top - placement.anchor_y + one_hu >= offset
        && (placement.occupied_bottom - st.current_height).abs() <= one_hu)
        .then(|| {
            (
                placement.anchor_y + crate::renderer::hwpunit_to_px(host_advance_hu, dpi),
                placement.occupied_bottom,
            )
        })
}
