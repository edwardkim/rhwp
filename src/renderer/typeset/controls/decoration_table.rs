//! 장식 표의 현재 쪽 컷과 다음 쪽 예약량 조회.
//! Shape 발행·표 포맷·대기열 반영·host 텍스트 배치는 수행하지 않는다.
mod row_fragment;

use super::super::FormattedTable;
use crate::model::{paragraph::Paragraph, table::Table};
use crate::renderer::hwpunit_to_px;
use crate::renderer::pagination::OverlayRowFragment;

pub(in crate::renderer::typeset) struct OverlayContinuation {
    pub first_unfit: usize,
    pub remaining_px: f64,
    pub reserve_px: f64,
    pub room: f64,
    pub row_fragment: Option<OverlayRowFragment>,
    /// 넘친 행을 이 쪽에 통째로 남겼을 때 표 위끝에서 본문 아래끝까지의 높이.
    pub body_clip: Option<f64>,
}

pub(super) fn whole_overlay_moves_to_next_page(
    para: &Paragraph,
    table: &Table,
    ft: &FormattedTable,
    next: Option<&Paragraph>,
    origin: f64,
    available: f64,
    profile: crate::model::provenance::LayoutCompatibilityProfile,
    dpi: f64,
) -> bool {
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    use crate::model::table::TablePageBreak;
    let common = &table.common;
    if profile.session_edited()
        || !profile.hwp5_stored_pagination_layout()
        || common.treat_as_char
        || !common.flow_with_text
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || !matches!(
            common.text_wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText
        )
        || table.caption.is_some()
    {
        return false;
    }
    let (Some(anchor), Some(first)) = (
        para.line_segs.last(),
        next.and_then(|p| p.line_segs.first()),
    ) else {
        return false;
    };
    if super::super::is_synthetic_line_seg(anchor)
        || super::super::is_synthetic_line_seg(first)
        || !super::super::stored_line_restarts_page(anchor, first)
    {
        return false;
    }
    let height = ft.effective_height
        + hwpunit_to_px(
            i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom),
            dpi,
        );
    let offset = hwpunit_to_px(
        crate::renderer::float_placement::signed_hwpunit(common.vertical_offset),
        dpi,
    );
    let room = available - origin - offset;
    // HWP5 raw 분할값 2는 RowBreak이다. 첫 행조차 들어가지 않는 경우에는
    // 잘못된 '분할 안 함' 가정 없이 같은 저장 쪽 경계를 따른다.
    let no_row_fits = match table.layout_page_break() {
        TablePageBreak::None => true,
        TablePageBreak::RowBreak => ft.row_heights.first().is_some_and(|height| *height > room),
        _ => false,
    };
    no_row_fits && offset >= 0.0 && height > 0.0 && height <= available && height > room
}

fn row_contains_cell_overlay(table: &Table, row: usize) -> bool {
    table.cells.iter().any(|cell| {
        usize::from(cell.row) == row
            && cell.row_span == 1
            && crate::renderer::float_placement::cell_contains_detached_paragraph_table(cell)
    })
}

fn overlay_opening_frame(table: &Table, available: f64, dpi: f64) -> f64 {
    crate::renderer::float_placement::rowbreak_fragment_bounds(
        table,
        available - hwpunit_to_px(i32::from(table.outer_margin_top), dpi),
        dpi,
        false,
        true,
    )
    .blank_bottom
}

#[allow(clippy::too_many_arguments)]
pub(super) fn continuation(
    para: &Paragraph,
    table: &Table,
    next_para: Option<&Paragraph>,
    ft: &FormattedTable,
    current_height: f64,
    dpi: f64,
    base_available_height: impl FnOnce() -> f64,
    whole_row_fits: impl FnOnce(usize, f64) -> bool,
    partial_row: impl FnOnce(usize, f64) -> Option<OverlayRowFragment>,
    closing_whole_row: impl FnOnce(usize, f64) -> Option<OverlayRowFragment>,
) -> Option<OverlayContinuation> {
    // [#7441] 잔여 행 컷은 흐름을 따라 쪽 하단에 닿는 문단 기준 표만 대상이다(#4568 원 범위).
    // 아래 앵커 식(흐름 높이 + 오프셋)도 문단 기준에서만 성립한다. 용지 기준 표는 흐름과
    // 무관한 절대 위치 개체라 한컴은 본문 끝이나 꼬리말을 넘어도 행을 다음 쪽으로 넘기지
    // 않는다 — table-ipc/table-complex(본문 안, 한컴 기준 PDF)·온새미로 표지 틀(꼬리말 영역까지,
    // 한컴 2020·2024: 다음 쪽 본문 무이동). 이 식을 용지 기준 표에 쓰면 본문 시작만큼
    // 표가 아래에 있다고 오판해 본문 안의 표를 잘랐고, 잘린 행은 다음 쪽 표에 가려 사라졌다.
    // 쪽 기준 위 정렬·RowBreak 표는 한컴 2020 인쇄에서 본문 끝을 넘는 행을
    // 다음 쪽으로 이월했다. 문단 흐름 높이를 더하지 않고 본문 기준 위치로 계산한다.
    use crate::model::shape::{VertAlign, VertRelTo};
    use crate::model::table::TablePageBreak;
    let offset = hwpunit_to_px(table.common.vertical_offset as i32, dpi);
    let anchor_y = match table.common.vert_rel_to {
        VertRelTo::Para => current_height + offset,
        VertRelTo::Page
            if table.common.vert_align == VertAlign::Top
                && table.common.flow_with_text
                && table.layout_page_break() == TablePageBreak::RowBreak =>
        {
            offset
                + hwpunit_to_px(
                    i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom),
                    dpi,
                )
        }
        _ => return None,
    };
    let room = base_available_height() - anchor_y;
    if room > 0.0 && ft.effective_height > room {
        // `cumulative_heights` 는 접두합(len = 행 수 + 1)이다 —
        // `cum[i]` 는 행 0..i 의 합이므로, 처음으로 room 을 넘는
        // 인덱스 i 는 "행 i-1 이 안 들어간다"는 뜻이다.
        let opening_frame = matches!(
            table.layout_page_break(),
            crate::model::table::TablePageBreak::RowBreak
        )
        .then(|| overlay_opening_frame(table, room, dpi));
        let first_unfit = ft
            .cumulative_heights
            .iter()
            .enumerate()
            .position(|(end, &bottom)| {
                bottom > room
                    || (end > 0
                        && opening_frame.is_some_and(|frame| bottom > frame)
                        && row_contains_cell_overlay(table, end - 1))
            })
            .map(|i| i.saturating_sub(1))
            .unwrap_or(ft.row_heights.len());
        if first_unfit > 0 && first_unfit < ft.row_heights.len() {
            let row_room = room - ft.cumulative_heights[first_unfit] - ft.cell_spacing;
            // 기존 셀 유닛 컷이 넘친 행의 끝과 다음 쪽의 시작을 이미 정한 경우
            // 그 컷이 외곽 괘선과 이어받기 양쪽을 소유한다.
            let row_fragment = partial_row(first_unfit, row_room);
            // 행 컷이 없고 글이 남은 자리에 다 들어가면 한/글은 그 행을 나누지 않고 이 쪽에
            // 둔다. 선언 높이 가운데 본문 아래끝을 넘는 빈 몫은 깎아 버린다(한컴 2020 Print:
            // 표 아래선이 본문 아래끝에 닿는다). 넘길 글이 없으므로 그 행 때문에 쪽을 열지 않는다.
            if row_fragment.is_none() && whole_row_fits(first_unfit, row_room) {
                let remaining_px = (ft.effective_height
                    - ft.cumulative_heights
                        .get(first_unfit + 1)
                        .copied()
                        .unwrap_or(ft.effective_height))
                .max(0.0);
                // 행 조각 없이 그 행까지 그리고(본문 아래끝에서 자름), 대기열은 다음 행부터다.
                return Some(OverlayContinuation {
                    first_unfit: first_unfit + 1,
                    remaining_px,
                    reserve_px: 0.0,
                    room,
                    row_fragment: None,
                    body_clip: Some(room),
                });
            }
            // 넘친 행을 통째로 넘기면 저장 첫 프레임에 남은 띠는 바로 앞의 온전한 행이 소유한다.
            // 그 행을 닫는 조각으로 삼고 대기열은 그대로 넘친 행부터 연다.
            let (first_unfit, row_fragment) = match row_fragment {
                Some(fragment) => (first_unfit, Some(fragment)),
                None => {
                    let last = first_unfit - 1;
                    let last_room = room - ft.cumulative_heights[last] - ft.cell_spacing;
                    match closing_whole_row(first_unfit, last_room) {
                        Some(fragment) => (last, Some(fragment)),
                        None => (first_unfit, None),
                    }
                }
            };
            let remaining_px = (ft.effective_height
                - ft.cumulative_heights
                    .get(first_unfit)
                    .copied()
                    .unwrap_or(0.0))
            .max(0.0);
            let remaining_px = row_fragment.as_ref().map_or(remaining_px, |fragment| {
                remaining_px - ft.row_heights[first_unfit] - ft.cell_spacing
                    + fragment.remaining_height
            });
            // [#5792] 잔여 행이 놓일 자리를 뒤따르는 흐름이 스스로
            // 만드는가? #4514 형상은 앵커 뒤 빈 필러 문단들이 표
            // 높이만큼 흐름을 만들므로(저장 사다리가 앵커 → 필러로
            // 연속 전진) 다음 쪽에 잔여 높이를 다시 예약하면 이중
            // 계상이다. 반대로 뒤 문단의 저장 vpos 가 앵커보다
            // **되감기면**(쪽 리셋) 그 문단은 새 쪽 상단에서 다시
            // 시작하는 좌표라 잔여 행의 자리가 어디에도 없다. 그때
            // 예약하지 않으면 다음 쪽 본문이 잔여 행 위에 겹쳐
            // 그려지고(2700727 3쪽 'Ⅱ. 곤충이용'·'1. 설치기준'),
            // 그 본문 표가 잔여 행의 페인트 상한을 깎아 행이 통째로
            // 사라진다(42행 중 17행 소실).
            let ladder_resets_after_anchor = next_para
                .and_then(|np| np.line_segs.first().map(|seg| seg.vertical_pos))
                .zip(para.line_segs.first().map(|seg| seg.vertical_pos))
                .is_some_and(|(next_vpos, anchor_vpos)| next_vpos < anchor_vpos);
            let reserve_px = if ladder_resets_after_anchor {
                remaining_px
            } else {
                0.0
            };
            return Some(OverlayContinuation {
                first_unfit,
                remaining_px,
                reserve_px,
                room,
                row_fragment,
                body_clip: None,
            });
        }
    }
    None
}

pub(super) fn whole_row_fits_query(
    engine: &crate::renderer::typeset::TypesetEngine,
    state: &crate::renderer::typeset::TypesetState,
    table: &Table,
    formatted: &FormattedTable,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    row: usize,
    available: f64,
) -> bool {
    row_fragment::whole_row_fits(engine, state, table, formatted, styles, row, available)
}

pub(super) fn closing_whole_row_query(
    engine: &crate::renderer::typeset::TypesetEngine,
    state: &crate::renderer::typeset::TypesetState,
    table: &Table,
    formatted: &FormattedTable,
    next: usize,
    available: f64,
) -> Option<OverlayRowFragment> {
    row_fragment::closing_whole_row(engine, state, table, formatted, next, available)
}

pub(super) fn partial_row_query(
    engine: &crate::renderer::typeset::TypesetEngine,
    state: &crate::renderer::typeset::TypesetState,
    table: &Table,
    formatted: &FormattedTable,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    row: usize,
    available: f64,
) -> Option<OverlayRowFragment> {
    row_fragment::query(engine, state, table, formatted, styles, row, available)
}
