//! [#7203] 빈 host 자리차지(TopAndBottom) 표의 **저장 앵커 원점**을 한 곳에서 정한다.
//!
//! 종전에는 같은 이름의 게이트가 `typeset.rs` 와 `layout.rs` 에 각각 있었고 산식이 갈렸다.
//!
//! ```text
//!   layout.rs   need = 높이 + 아래여백 − 위여백 ,  윗변 = vpos − 위여백
//!   typeset.rs  need = 높이 + 위여백 + 아래여백 ,  윗변 = vpos
//! ```
//!
//! 대칭 여백(283/283)이면 need 가 `2 × 위여백` 만큼, 윗변이 `위여백` 만큼 갈린다. 그래서
//! 같은 표를 두고 **조판은 저장 앵커를 거부하고 렌더는 수용**하는 구간이 생기고, 둘 다
//! 수용해도 원점이 3.77px 어긋난다. `hwpctl_API_v2.4.hwp` 의 어긋난 자리차지 표는
//! 예외 없이 이 구간에 있었다(사다리 간격이 `높이 + 66 HU`).
//!
//! ## 정본이 정하는 원점
//!
//! `pdf/hwpctl_API_v2.4-hwp-2020.pdf` 의 가로 괘선과 원본 저장 사다리를 대조하면
//!
//! ```text
//!   정본 윗변 = 본문 상단 + (앵커 vpos − 위 바깥여백)      잔차 +0.26 .. +0.74px (9건)
//! ```
//!
//! 즉 저장 `vpos` 는 표 상자의 상단이 아니라 **위 바깥여백 뒤**를 가리킨다. 그러면 앵커
//! 아래로 필요한 공간은 `높이 + 아래여백 − 위여백` 이다. 이 모듈이 그 한 규칙을 갖고,
//! 조판·렌더가 같은 값을 소비한다.

use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::table::Table;
use crate::renderer::hwpunit_to_px;

/// 구현이 합성한 줄은 저장 사다리의 증거가 아니다.
fn stored_seg(para: &Paragraph) -> Option<&LineSeg> {
    para.line_segs
        .iter()
        .find(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
}

fn stored_vpos(para: &Paragraph) -> Option<i64> {
    stored_seg(para).map(|seg| i64::from(seg.vertical_pos))
}

/// A successor on a new saved page does not authenticate spacing between two
/// stacked empty anchors. The preceding table's split policy does not change
/// which frame owns that successor. Both pagination and paint use this query.
pub(crate) fn stored_anchor_successor_rewinds(
    profile: crate::model::provenance::LayoutCompatibilityProfile,
    para: &Paragraph,
    next: &Paragraph,
) -> bool {
    use crate::model::control::Control;

    // #11077 HWPX에서 단독 인라인 표는 저장 줄을 따라 새 쪽에서 시작한다.
    // #9618 자리차지 표는 앵커 줄만 되감겨도 표 사이 간격을 보존해야 한다.
    (profile.hwp5_stored_pagination_layout()
        || (profile.hwpx_stored_layout()
            && profile.hwpx_container()
            && matches!(
                (next.line_segs.as_slice(), next.controls.as_slice()),
                ([line], [Control::Table(table)])
                    if line.vertical_pos == 0 && table.common.treat_as_char
            )))
        && !profile.session_edited()
        && !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && !next.stored_text_partition_is_dirty()
        && !next.cell_format_vpos_dirty
        && para.line_segs.len() == 1
        && next.line_segs.len() == 1
        && [&para.line_segs[0], &next.line_segs[0]].iter().all(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && line.vertical_pos >= 0
                && line.line_height > 0
        })
        && next.line_segs[0].vertical_pos < para.line_segs[0].vertical_pos
}

/// [#9673] 빈 앵커 자리차지 표 뒤에 다시 빈 앵커 자리차지 표가 올 때, 저장 사다리가 뒤 문단 첫
/// 줄을 앞 표의 바깥 상자 아래끝(문단 윗변 + 세로 오프셋 + 위 여백 + 높이 + 아래 여백)에 두었는가.
///
/// 한/글은 자리차지 개체가 차지한 띠 아래로 **줄**을 밀어낸다. 띠가 host 줄·줄간격·문단 뒤
/// 간격·다음 문단 앞 간격을 합한 자연 흐름보다 깊으면, 뒤 줄은 띠 아래끝에서 시작하고 그 간격들은
/// 띠 안에 묻힌다. 보도자료 156365417 문단 0 → 1: vpos 0 → 23717 = 40 + 141 + 23395 + 141
/// (host 뒤 간격 852·줄간격 1052 는 전진하지 않음, 한/글 2020 Print 뒤 표 위 괘선 447.65px).
///
/// 위·아래 캡션은 캡션 줄과 간격까지 상자 높이에 든다. 1741000-202000012 57쪽: 문단 0 → 1 vpos
/// 0 → 20615 = 283 + 캡션 1800 + 18249 + 283 이고 오프셋은 -1854 다(한/글 인쇄본 뒤 표의 캡션이
/// 앞 표 바로 아래에서 시작한다).
///
/// 저장 증거가 1 HWPUNIT 까지 같을 때만 참이다. 사다리가 표-표 간격을 따로 증언하는 문서(#1133·
/// #1863)는 등식이 깨져 종전 계약에 남는다.
///
/// 띠의 원점은 host **문단 윗변**이다. host 의 저장 첫 줄 vpos 는 그 윗변에 문단 앞 간격을 더한
/// 줄 위치이므로 윗변은 `vpos − 앞 간격`이다(`para_spacing_before_hu`, ParaShape 저장값 ÷ 2).
/// 대구고등학교 가정통신문 41161219: 문단 0 앞 간격 200, vpos 200 → 문단 1 vpos 7782
/// = 0 + 141 + 7500 + 141(한/글 2024 Print 뒤 표 위 괘선 219px = 본문 113.4 + (7782+141)HU).
pub(crate) fn stored_empty_anchor_stack_closes_at_outer_box(
    para: &Paragraph,
    next: &Paragraph,
    table: &Table,
    para_spacing_before_hu: i64,
) -> bool {
    crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        && stored_float_box_closes_at_next_host(para, next, table, para_spacing_before_hu)
}

/// 위 등식만 본다. 앞 표의 배치 종류(자리차지·어울림)는 소비자가 정한다.
fn stored_float_box_closes_at_next_host(
    para: &Paragraph,
    next: &Paragraph,
    table: &Table,
    para_spacing_before_hu: i64,
) -> bool {
    use crate::model::control::Control;
    use crate::renderer::float_placement::{
        captioned_table_flow_vertical_offset_hu, para_relative_float_table_host,
        stored_empty_host_frame::stored_vertical_caption_hu,
    };
    if table.common.treat_as_char
        || table.common.vert_rel_to != crate::model::shape::VertRelTo::Para
        || crate::renderer::layout::para_has_non_whitespace_text(para)
        || !para_relative_float_table_host(next)
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || next.stored_text_partition_is_dirty()
        || next.cell_format_vpos_dirty
    {
        return false;
    }
    // host 의 띠는 이 표 하나가 정한다. 여러 개체가 쌓인 host 는 띠 아래끝을 따로 재야 한다.
    let floats = para
        .controls
        .iter()
        .filter(|control| match control {
            Control::Table(t) => !t.common.treat_as_char,
            Control::Picture(p) => !p.common.treat_as_char,
            Control::Shape(s) => !s.common().treat_as_char,
            _ => false,
        })
        .count();
    // 위 캡션은 바깥 상자의 첫 내용이라 음수 오프셋이 상자를 문단 위로 올리지 않는다.
    let offset = captioned_table_flow_vertical_offset_hu(table);
    if floats != 1 || offset < 0 {
        return false;
    }
    let box_bottom = i64::from(offset)
        + i64::from(table.outer_margin_top)
        + stored_vertical_caption_hu(table).unwrap_or(0)
        + i64::from(table.common.height)
        + i64::from(table.outer_margin_bottom);
    match (stored_vpos(para), stored_vpos(next)) {
        (Some(current), Some(following)) => {
            let origin = current - para_spacing_before_hu.max(0);
            following > current && (following - origin - box_bottom).abs() <= 1
        }
        _ => false,
    }
}

/// 앞 빈 앵커 표의 확정 상자가 뒤 문단의 **줄**에서 닫혔을 때, 흐름을 뒤 문단의 **윗변**으로
/// 되돌리는 거리(px).
///
/// 저장 상자의 끝은 뒤 문단의 첫 줄이고 문단 윗변은 거기서 앞 간격만큼 위다. 뒤 문단이 문단 기준
/// 자리차지 표의 host 이면 표의 세로 오프셋을 그 윗변에서 잰다(01770 변호사법 보도자료 1쪽:
/// 줄 20384 − 앞 간격 1000 + 오프셋 1966 + 위 여백 138 = 21488, 한/글 2020 Print 위 괘선 380.7px).
/// 글 문단은 줄 원점을 그대로 쓰므로 대상이 아니다. 조판과 그리기가 같은 값을 소비한다.
/// 상자 끝은 호출자가 이미 확정했으므로 옆 차선이 없는 어울림 표도 같다(농촌진흥청 보도자료
/// 1쪽: 어울림 머리 표 141 + 15567 + 141 = 뒤 줄 15849, 제목 표 원점 15849 − 앞 간격 300).
pub(crate) fn closed_stack_successor_lift_px(
    para: &Paragraph,
    next: &Paragraph,
    table: &Table,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    let spacing_before = |p: &Paragraph| {
        styles
            .para_styles
            .get(p.para_shape_id as usize)
            .map_or(0.0, |style| style.spacing_before.max(0.0))
    };
    let host_spacing_hu = i64::from(crate::renderer::px_to_hwpunit(spacing_before(para), dpi));
    let lift = spacing_before(next);
    (lift > 0.0 && stored_float_box_closes_at_next_host(para, next, table, host_spacing_hu))
        .then_some(lift)
}

/// 표 host 문단이 뒤 빈 앵커의 줄에서 닫힐 때 문단 끝을 상자 아래끝에서 되돌리는 거리(px).
///
/// 이 형상에서는 host 뒤 간격이 띠에 묻히고(더하지 않고) 흐름은 뒤 문단의 윗변에 놓인다. 문단을
/// 마감하는 조판과 그리기가 [`stored_empty_anchor_stack_closes_at_outer_box`] 와 같은 판정을 쓰게 한다.
pub(crate) fn closed_stack_paragraph_end_lift_px(
    para: &Paragraph,
    next: Option<&Paragraph>,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    let next = next?;
    let spacing_before = |p: &Paragraph| {
        styles
            .para_styles
            .get(p.para_shape_id as usize)
            .map_or(0.0, |style| style.spacing_before.max(0.0))
    };
    let host_spacing_hu = i64::from(crate::renderer::px_to_hwpunit(spacing_before(para), dpi));
    para.controls
        .iter()
        .any(|control| {
            matches!(control, crate::model::control::Control::Table(table)
                if stored_empty_anchor_stack_closes_at_outer_box(para, next, table, host_spacing_hu))
        })
        .then(|| spacing_before(next))
}

/// 저장 host 기준의 표 윗변 offset 과 흐름 점유 끝(HWPUNIT).
///
/// 저장 사다리가 무엇을 쟀는지에 따라 `vpos` 의 뜻이 갈린다.
///
/// - 다음 앵커가 `높이 + 양쪽 여백`만큼 **정확히** 전진하면 `vpos` 는 **바깥 여백 상자의
///   위끝**이다. 표 자신의 윗변은 거기서 `outMargin.top` 만큼 아래고, 점유 끝은
///   `vpos + 상자 높이` 그대로다(`om_top + 높이 + om_bottom` 과 같다).
/// - 그 밖의 수용된 저장 앵커는 위여백 **뒤**를 가리키므로 윗변이 `vpos − om_top` 이다.
///
/// [#7203] 앞 갈래는 종전에 offset 0 이었다 — paint 와 예약을 맞추려는 값이었지 기하가
/// 아니었다. `pdf/hwpctl_API_v2.4-hwp-2020.pdf` 전수 대조가 두 갈래를 갈라 준다.
///
/// ```text
///   사다리 advance == 높이+위+아래  (18건)  정본 − rhwp = +3.41px  ← 위여백 한 개만큼 위였다
///   사다리 advance == 높이 + 66HU   (16건)  정본 − rhwp = +0.55px  ← 이미 맞다
/// ```
///
/// 두 코호트는 같은 문서·같은 선언 여백(283HU)이고 사다리 간격만 다르다. 점유 끝은
/// 양쪽 모두 바뀌지 않으므로 예약 높이는 그대로다.
///
/// 문단 앞 간격이 있으면 저장 `vpos` 는 문단 윗변에서 그 간격만큼 아래인 **줄**이다. 표는
/// 문단 윗변에서 재므로 사다리 간격은 `높이 + 위 + 아래 − 앞 간격` 이고 윗변은
/// `vpos − 앞 간격 + om_top` 이다. 위 「높이 + 66HU」 무리가 이 형상이다(566 − 앞 간격 500).
/// 03761 이유서 1쪽: 앞 간격 300, 줄 300 → 뒤 줄 6460 = 0 + 283 + 5894 + 283, 한/글 2020
/// Print 위 괘선 112.2px = 본문 108.5 + 283HU.
pub(crate) fn stored_topbottom_object_span(
    para: &Paragraph,
    next_para: Option<&Paragraph>,
    table: &Table,
    para_spacing_before_hu: i64,
) -> (i64, i64) {
    if let Some(outer_box_height) = stored_topbottom_flow_advance_hu(para, next_para, table) {
        // 닫힌 세로 바깥 상자의 위여백은 좌우 여백과 별개다.
        // 위·아래가 0인 구분선 표도 같은 값 0을 소비한다.
        let top = stored_outer_box_table_top_hu(table);
        let offset = if offset_float_follows_inline_line(para, table) {
            i64::from(table.common.vertical_offset)
        } else {
            0
        };
        (top + offset, outer_box_height)
    } else if let Some(occupied) =
        stored_box_below_paragraph_top_hu(para, next_para, table, para_spacing_before_hu)
    {
        (
            stored_outer_box_table_top_hu(table) - para_spacing_before_hu,
            occupied,
        )
    } else {
        let top = -i64::from(table.outer_margin_top);
        (
            top,
            top + i64::from(table.common.height) + i64::from(table.outer_margin_bottom),
        )
    }
}

/// 저장 줄이 문단 앞 간격 뒤에 있고 바깥 상자가 문단 윗변에서 뒤 줄까지 정확히 닫힐 때,
/// 저장 줄에서 잰 상자 끝(HWPUNIT). 앞 간격이 없으면 `stored_topbottom_flow_advance_hu` 가 맡는다.
pub(crate) fn stored_box_below_paragraph_top_hu(
    para: &Paragraph,
    next_para: Option<&Paragraph>,
    table: &Table,
    para_spacing_before_hu: i64,
) -> Option<i64> {
    if para_spacing_before_hu <= 0 || table.common.vertical_offset != 0 {
        return None;
    }
    let occupied = i64::from(table.common.height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom)
        - para_spacing_before_hu;
    let current = stored_vpos(para)?;
    let next = next_para.and_then(stored_vpos)?;
    (current >= para_spacing_before_hu && (next - current - occupied).abs() <= 1)
        .then_some(occupied)
}

/// 다음 저장 줄로 인증된 바깥 상자 안에서 표 본체가 시작하는 위치.
/// 세로 원점은 원본 위여백을 소비하며, 좌우 여백의 대칭 여부로 바꾸지 않는다.
pub(crate) fn stored_outer_box_table_top_hu(table: &Table) -> i64 {
    i64::from(table.outer_margin_top)
}

/// 저장 사다리가 증명한 전체 흐름 상자의 advance. 단순 테두리 원점은
/// 이 높이를 증명하지 않으므로 None을 반환한다. 조판 원점 선택과 최종 flow 소비가
/// 같은 근거를 사용하며, paint 좌표 차이를 예약 높이로 오인하지 않는다.
pub(crate) fn stored_topbottom_flow_advance_hu(
    para: &Paragraph,
    next_para: Option<&Paragraph>,
    table: &Table,
) -> Option<i64> {
    let outer_box_height = i64::from(table.common.height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    let offset = if offset_float_follows_inline_line(para, table) {
        i64::from(table.common.vertical_offset)
    } else {
        0
    };
    let occupied_height = outer_box_height + offset;
    let stored_outer_box = stored_vpos(para)
        .zip(next_para.and_then(stored_vpos))
        .is_some_and(|(current, next)| next - current == occupied_height);
    stored_outer_box.then_some(occupied_height)
}

/// 같은 저장 줄의 인라인 표가 양수 offset float 앞 공간에 들어가는가.
/// 실제 소유 줄과 바깥 상자를 대조하며 다른 가시 개체는 추정하지 않는다.
fn offset_float_follows_inline_line(para: &Paragraph, table: &Table) -> bool {
    use crate::model::control::Control;
    let offset = table.common.vertical_offset;
    offset > 0
        && offset <= i32::MAX as u32
        && para.controls.len() > 1
        && para.controls.iter().enumerate().all(|(ci, control)| {
            let Control::Table(sibling) = control else {
                return false;
            };
            if std::ptr::eq(sibling.as_ref(), table) {
                return true;
            }
            sibling.common.treat_as_char
                && sibling.caption.is_none()
                && crate::renderer::layout::control_line_seg_index(para, ci)
                    .and_then(|owner| para.line_segs.get(owner))
                    .is_some_and(|line| {
                        line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                            && i64::from(line.line_height)
                                == i64::from(sibling.common.height)
                                    + i64::from(sibling.outer_margin_top)
                                    + i64::from(sibling.outer_margin_bottom)
                            && line.line_height > 0
                            && line.line_height as u32 <= offset
                    })
        })
}

/// 원본 저장 사다리가 빈 호스트 표의 전체 바깥 상자를 증명하는가.
/// 셀 수 대신 실제 점유 높이와 다음 문단 원점을 대조한다. 내용이 선언보다
/// 커졌거나 편집된 문단은 저장 상자로 강제하지 않고 재조판 경로에 남긴다.
pub(crate) fn stored_empty_topbottom_outer_box_is_valid(
    para: &Paragraph,
    next_para: Option<&Paragraph>,
    table: &Table,
    measured_height: Option<f64>,
    dpi: f64,
) -> bool {
    use crate::model::control::Control;
    !para
        .text
        .chars()
        .any(|c| !c.is_whitespace() && c > '\u{001F}' && c != '\u{FFFC}')
        && !para.stored_text_partition_is_dirty()
        && next_para.is_some_and(|next| !next.stored_text_partition_is_dirty())
        && crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        && (table.common.vertical_offset == 0 || offset_float_follows_inline_line(para, table))
        && table.common.height > 0
        && table.common.height <= i32::MAX as u32
        && (para
            .controls
            .iter()
            .filter(|c| matches!(c, Control::Table(_)))
            .count()
            == 1
            || offset_float_follows_inline_line(para, table))
        && stored_topbottom_flow_advance_hu(para, next_para, table).is_some()
        && measured_height
            .is_some_and(|height| height <= hwpunit_to_px(table.common.height as i32, dpi) + 0.5)
}

/// 다음 저장 `vpos` 사다리가 이 개체가 점유할 높이를 실제로 비우는가 [#3925].
///
/// 비우지 않는 host 의 raw `vpos` 를 물리 anchor 로 읽으면 개체가 사다리보다 훨씬 아래에
/// 놓여 쪽 소비가 부풀고 뒤 문단이 다음 쪽으로 밀린다 — `36324768_결재문서본문.hwpx`
/// pi=11 은 host `lh` 가 14.7px 인데 표는 253.1px 라 쪽 소비가 187px 늘어 2→3쪽이 됐다.
/// host 줄 높이만으로는 #3738 표적을 악화시키므로 다음 문단과의 `vpos` 간격만 증거로 쓴다.
pub(crate) fn stored_ladder_leaves_object_room(
    para: &Paragraph,
    next_para: Option<&Paragraph>,
    table: &Table,
) -> bool {
    let (_, occupied_bottom) = stored_topbottom_object_span(para, next_para, table, 0);
    let need = occupied_bottom.max(0);
    match (stored_vpos(para), next_para.and_then(stored_vpos)) {
        (Some(current), Some(next)) => next - current >= need,
        _ => false,
    }
}

/// 저장 앵커가 가리키는 표 상자 윗변 — 단 상단 기준 px. 쓸 수 없으면 `None`.
///
/// `available_px` 는 단(칸) 높이다. 반환값은 그 단 상단으로부터의 offset 이라
/// 조판(상대 lane)과 렌더(절대 lane)가 각자의 기준점만 더하면 된다.
pub(crate) fn stored_single_topbottom_top_px(
    para: &Paragraph,
    next_para: Option<&Paragraph>,
    table: &Table,
    available_px: f64,
    dpi: f64,
    para_spacing_before_hu: i64,
) -> Option<f64> {
    // 문단 기준 세로 오프셋이 걸린 개체는 상자 윗변이 `앵커 + 오프셋` 이라 이 산식이
    // 성립하지 않는다. 오프셋을 더해 읽을 근거(정본 실측)가 없으므로 흐름 배치에 맡긴다.
    // `rowbreak-problem-pages.hwp` 구역1 의 `vertical_offset` 152·3019 HU 표가 이 갈래다 —
    // 앵커를 그대로 믿으면 본문이 쪽 밖 480px 까지 밀린다.
    if table.common.vertical_offset != 0 {
        return None;
    }
    let current = stored_vpos(para)?;
    let next = next_para.and_then(stored_vpos)?;
    // vpos 가 다음 문단에서 되감기면 이 표는 다음 물리 쪽의 첫 anchor 일 수 있다.
    // raw vpos 를 현재 쪽 좌표로 강제하면 p14 그림 8처럼 상단 그림이 하단에 떨어진다.
    if next <= current {
        return None;
    }
    if stored_box_below_paragraph_top_hu(para, next_para, table, para_spacing_before_hu).is_none()
        && !stored_ladder_leaves_object_room(para, next_para, table)
    {
        return None;
    }
    let (top_offset, _) =
        stored_topbottom_object_span(para, next_para, table, para_spacing_before_hu);
    let top = hwpunit_to_px((current + top_offset) as i32, dpi);
    let bottom = top + hwpunit_to_px(table.common.height as i32, dpi);
    // 본문 안에 온전히 드는 앵커만 물리 좌표로 읽는다.
    (top >= -0.5 && bottom <= available_px + 0.5).then_some(top)
}

/// 한 칸 RowBreak 표의 저장 줄이 개체 높이 안에서 되감기고, 되감긴 뒤의 글까지 더하면 개체
/// 높이를 넘을 때 쪽별 글 높이의 합(HWPUNIT). 그 개체 높이는 첫 쪽 조각의 상자일 뿐이므로 표
/// 전체가 그 높이에 든다고 볼 수 없다(문서 #812 7쪽: 개체 68147HU = 첫 조각 글 67013HU + 안 여백
/// 1134HU, 다음 쪽 글 10600HU).
pub(crate) fn stored_single_cell_frames_extent_hu(table: &Table) -> Option<i64> {
    use crate::model::control::Control;
    use crate::model::paragraph::LineSeg;
    use crate::model::table::TablePageBreak;
    let [cell] = table.cells.as_slice() else {
        return None;
    };
    if table.common.treat_as_char
        || table.row_count != 1
        || table.col_count != 1
        || table.layout_page_break() != TablePageBreak::RowBreak
        || cell.dirty_flag
    {
        return None;
    }
    let padding = cell.effective_padding(&table.padding);
    let object =
        i64::from(table.common.height) - i64::from(padding.top) - i64::from(padding.bottom);
    let (mut frames, mut bottom, mut previous) = (0_i64, 0_i64, None);
    for paragraph in &cell.paragraphs {
        if paragraph.stored_text_partition_is_dirty()
            || paragraph.cell_format_vpos_dirty
            || paragraph.line_segs.is_empty()
            || paragraph.controls.iter().any(
                |control| matches!(control, Control::ColumnDef(columns) if columns.column_count > 1),
            )
        {
            return None;
        }
        for line in &paragraph.line_segs {
            if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || line.vertical_pos < 0 {
                return None;
            }
            if previous.is_some_and(|top| line.vertical_pos < top) {
                if frames == 0 && bottom > object {
                    return None;
                }
                frames += bottom;
                bottom = 0;
            }
            bottom = bottom.max(i64::from(line.vertical_pos) + i64::from(line.line_height));
            previous = Some(line.vertical_pos);
        }
    }
    (frames > 0 && frames + bottom > object).then_some(frames + bottom)
}

/// 저장 개체 높이가 첫 쪽 조각의 상자일 뿐인 한 칸 표인가.
pub(crate) fn stored_single_cell_continues_past_object(table: &Table) -> bool {
    stored_single_cell_frames_extent_hu(table).is_some()
}

/// 단일 셀의 저장 높이는 내용 뒤의 빈 밴드까지 소유할 수 있다.
/// 첫 개체 높이 뒤의 잔여 셀 높이와 양끝 바깥 여백이 다음 쪽 첫 줄 위치와
/// 같으면, 작은 개체 높이는 전체 표가 아니라 첫 조각의 높이다.
/// 저장 문자 줄이 첫 조각에 모두 들어가는 경우만 빈 꼬리 밴드를 이어받는다.
pub(crate) fn stored_single_cell_first_frame_height_hu(
    para: &Paragraph,
    next_para: Option<&Paragraph>,
    table: &Table,
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    use crate::model::table::TablePageBreak;
    if para.stored_text_partition_is_dirty()
        || !para.text.trim().is_empty()
        || para.controls.len() != 1
        || para.line_segs.len() != 1
        || para.line_segs[0].segment_width != 0
        || table.common.treat_as_char
        || !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        || table.common.vertical_offset != 0
        || table.caption.is_some()
        || table.row_count != 1
        || table.col_count != 1
        || table.cells.len() != 1
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
    {
        return None;
    }
    let cell = &table.cells[0];
    let next = next_para?;
    let host_y = stored_vpos(para)?;
    let next_y = stored_vpos(next)?;
    if next.stored_text_partition_is_dirty()
        || cell.row != 0
        || cell.col != 0
        || cell.row_span != 1
        || cell.col_span != 1
        || cell.height <= table.common.height
        || host_y <= 0
        || next_y <= 0
        || next_y >= host_y
        || cell.paragraphs.is_empty()
    {
        return None;
    }
    let tail = i64::from(cell.height) - i64::from(table.common.height);
    let continuation_end =
        tail + i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom);
    if continuation_end != next_y {
        return None;
    }
    let padding = cell.effective_padding(&table.padding);
    for paragraph in &cell.paragraphs {
        if paragraph.stored_text_partition_is_dirty()
            || !paragraph.controls.is_empty()
            || paragraph.line_segs.is_empty()
            || paragraph.line_segs.iter().any(|line| {
                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                    || line.vertical_pos < 0
                    || i64::from(line.vertical_pos)
                        + i64::from(line.line_height)
                        + i64::from(padding.top)
                        + i64::from(padding.bottom)
                        > i64::from(table.common.height)
            })
        {
            return None;
        }
    }
    Some(table.common.height as i32)
}

/// 글 없는 host 의 저장 줄이 문단 기준 자리차지 표 **아래로 밀린** 형상의 표 본체 윗변(HU,
/// 단 원점 기준). 앞 문단의 저장 끝(마지막 줄 + 줄간격 + 문단 뒤 간격)에서 표 바깥 상자
/// (위 여백 + 높이 + 아래 여백)를 지나면 정확히 host 저장 줄이 시작할 때, 한/글은 표를 앞
/// 문단 끝에 두고 host 줄을 그 아래에 놓은 것이다(07362 516쪽: 앞 끝 15452 + 1000 +
/// 700 + 280 = 17432, 17432 + 283 + 5048 + 283 = host 23046). host 줄을 표 원점으로
/// 읽으면 표가 바깥 상자 높이만큼 아래로 내려간다. 위로 향한 세로 오프셋은 앞 문단 끝에
/// 막혀 표 원점을 옮기지 못한다(07362 499쪽: 오프셋 -2946, 앞 끝 16936 + 141 + 14012 +
/// 141 = host 31230, 한/글 표 윗변 = 앞 끝 + 141). 아래로 향한 오프셋은 앞 문단 끝에서
/// 표 상자를 그만큼 더 내리고 host 줄도 함께 밀린다(07362 500쪽 pi=3894: 오프셋 408,
/// 앞 끝 30624 + 408 + 283 + 4765 + 283 = host 36363, 한/글 표 윗변 = 앞 끝 + 408 + 283).
pub(crate) fn stored_pushed_host_float_top_hu(
    prev_para: Option<&Paragraph>,
    prev_spacing_after_hu: i32,
    para: &Paragraph,
    table: &Table,
) -> Option<i64> {
    let prev = prev_para?;
    if table.caption.is_some() {
        return None;
    }
    let host_vpos = stored_pushed_host_line_vpos_hu(para, table)?;
    pushed_host_float_top_hu(prev, prev_spacing_after_hu, table, host_vpos)
}

/// 앞 문단의 마지막 줄이 파일에 저장된 위치. 앞 흐름의 줄 수가 바뀌면 글 문단의 줄 좌표는 다시
/// 이어지지만 표를 든 호스트의 줄은 파일 좌표로 남는다. 두 문단의 이웃 관계는 같은 파일 좌표로
/// 비교한다(문서 #652 44쪽: 앞 문단 저장 19440 → 이어진 좌표 140400, 호스트 35526).
fn stored_last_line_vpos_hu(para: &Paragraph) -> Option<i64> {
    if let Some(source) = para
        .source_line_seg_vertical_pos
        .as_ref()
        .and_then(|source| source.last())
    {
        return Some(i64::from(*source));
    }
    // 이어진 좌표로 다시 적힌 문단은 파일의 첫 줄 원점만 따로 지닌다.
    let (first, last) = (para.line_segs.first()?, para.line_segs.last()?);
    let origin = para
        .layout_stored_first_origin
        .unwrap_or(first.vertical_pos);
    Some(i64::from(last.vertical_pos) + i64::from(origin) - i64::from(first.vertical_pos))
}

/// 앞 문단의 줄 좌표가 파일 좌표에서 옮겨졌는가.
pub(crate) fn line_positions_left_source(para: &Paragraph) -> bool {
    para.line_segs
        .last()
        .is_some_and(|line| stored_last_line_vpos_hu(para) != Some(i64::from(line.vertical_pos)))
}

fn pushed_host_float_top_hu(
    prev: &Paragraph,
    prev_spacing_after_hu: i32,
    table: &Table,
    host_vpos: i64,
) -> Option<i64> {
    let last = prev.line_segs.last()?;
    if prev.stored_text_partition_is_dirty()
        || prev.cell_format_vpos_dirty
        || last.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || last.line_height <= 0
        || prev_spacing_after_hu < 0
    {
        return None;
    }
    let prev_end = stored_last_line_vpos_hu(prev)?
        + i64::from(last.line_height)
        + i64::from(last.line_spacing.max(0))
        + i64::from(prev_spacing_after_hu);
    let offset = i64::from(
        crate::renderer::float_placement::signed_hwpunit(table.common.vertical_offset).max(0),
    );
    let extent = offset
        + i64::from(table.outer_margin_top)
        + i64::from(table.common.height)
        + i64::from(table.outer_margin_bottom);
    (prev_end >= 0 && prev_end + extent == host_vpos)
        .then(|| prev_end + offset + i64::from(table.outer_margin_top))
}

/// 표 아래로 밀린 host 줄 형상이 될 수 있는 글 없는 host 의 저장 줄 위치(HU, 단 원점 기준).
/// 문단 기준 자리차지 표 하나만 든 빈 host 의 유일한 저장 줄일 때만 돌려준다(캡션은 상자의 일부).
/// 표 본체 끝 + 아래 여백이 이 위치와 같으면 host 줄은 표 아래를 점유한다 — 표 원점이
/// 앞 문단 끝에서 왔든 쪽 첫머리의 다른 저장 근거에서 왔든 같다(07362 481쪽: 쪽 나누기
/// 뒤 표 윗변 3241 + 24048 + 141 = host 27430, 한/글은 다음 문단을 host 줄 1100 + 772
/// 뒤에 둔다).
pub(crate) fn stored_pushed_host_line_vpos_hu(para: &Paragraph, table: &Table) -> Option<i64> {
    if !crate::renderer::float_placement::is_para_topbottom_float(&table.common) {
        return None;
    }
    pushed_host_line_vpos_hu(para, table)
}

/// 글 없는 host 의 저장 줄이 쪽 위끝에서 잰 표 바깥 상자의 바로 아래에 있고 앞 문단이 그 위에 없는가.
/// 그러면 저장할 때 표와 host 줄이 함께 새 쪽을 열었다. 표 상자만 앞 쪽에 들고 그 아래 host 줄이
/// 들지 않는 자리에서 한/글은 둘을 함께 넘긴다(문서 #731 44·45쪽: 앞 51000, host 14032 = 283 +
/// 13466 + 283, 남은 196.2px 에 상자 187.1px 는 들지만 줄 13.6px 는 들지 않는다).
pub(crate) fn stored_host_line_closes_table_at_page_top(
    prev: &Paragraph,
    para: &Paragraph,
    table: &Table,
    height_with_caption_hu: i32,
) -> bool {
    let (Some(previous), Some(host)) = (
        stored_last_line_vpos_hu(prev),
        stored_pushed_host_line_vpos_hu(para, table),
    ) else {
        return false;
    };
    // 상자가 쪽 위끝에서 시작해 host 줄 바로 위에서 닫히면, 앞 문단의 끝 줄은 같은 쪽에 있을 수
    // 없다. 그 줄의 좌표가 host 보다 작아도 같다(문서 #744 79쪽: 앞 14870, host 37628 = 캡션 3370
    // + 표 34258).
    previous > 75
        && (host
            - i64::from(table.outer_margin_top)
            - i64::from(height_with_caption_hu)
            - i64::from(table.outer_margin_bottom))
        .abs()
            <= 75
}

/// 글 없는 host 의 저장 줄이 문단 기준 **어울림** 표의 바깥 상자 아래로 밀린 형상의 표 본체
/// 윗변(HU, 단 원점 기준). 어울림 표라도 표 옆에 글줄 자리가 없으면 한/글은 host 줄을 표
/// 아래에 둔다. 저장 증거는 자리차지 표의 [`stored_pushed_host_float_top_hu`] 와 같은
/// 등식이다(경찰대학 발전방안 36쪽 pi=133: 앞 끝 1980 + 1100 + 880 + 500 = 4460,
/// 4460 + 283 + 21196 + 283 = host 26222, 한/글 표 윗변 = 4743). 표 옆 차선에 놓인 host
/// 줄은 표 바깥 상자의 끝이 아니라 문단 상단에 저장되므로 이 등식을 만족하지 않는다.
pub(crate) fn stored_pushed_square_host_float_top_hu(
    prev_para: Option<&Paragraph>,
    prev_spacing_after_hu: i32,
    para: &Paragraph,
    table: &Table,
) -> Option<i64> {
    use crate::model::shape::{TextWrap, VertRelTo};
    if !matches!(table.common.text_wrap, TextWrap::Square)
        || !matches!(table.common.vert_rel_to, VertRelTo::Para)
        || table.caption.is_some()
    {
        return None;
    }
    let host_vpos = pushed_host_line_vpos_hu(para, table)?;
    pushed_host_float_top_hu(prev_para?, prev_spacing_after_hu, table, host_vpos)
}

/// 글 있는 host 의 **마지막 줄**에 앵커된 문단 기준 어울림 표가 다음 문단을 자기 바깥 상자
/// 아래로 민 저장 사다리의 앵커 줄 색인.
///
/// 문단 기준 세로 오프셋은 앵커 줄(표 제어 문자가 실린 줄)이 놓인 자리에서 잰다(그림·도형의
/// `stored_band_after_last_anchor_line_offset_hu` 와 같은 한/글 규칙). 앵커 줄이 문단의
/// 마지막 줄이고 오프셋이 그 줄을 지나면 표 옆에 흐를 글줄이 없으므로, 표 띠는 문단 글 뒤에
/// 놓이고 다음 문단이 띠 아래로 밀린다. 경찰대학 발전방안 42쪽 pi=152: 표 제어 문자는
/// 마지막 줄(쪽 안 vpos 3960), 다음 문단 vpos 34726 = 3960 + 오프셋 2127 + 여백 283 +
/// 높이 28073 + 여백 283. 한/글 2022 Print 는 표를 문단 글 세 줄 뒤(윗변 6370)에 그린다.
///
/// 저장 간격이 표 상자(오프셋 + 바깥 여백 + 높이)와 **정확히** 같을 때만 받아들인다.
/// 문단이 쪽을 넘어 나뉘어 앞 줄이 앞 쪽에 있어도 앵커 줄과 다음 문단은 같은 쪽 좌표다.
pub(crate) fn stored_square_band_after_last_anchor_line(
    para: &Paragraph,
    next: Option<&Paragraph>,
    table: &Table,
    control_index: usize,
) -> Option<usize> {
    use crate::model::control::Control;
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    let stored = |p: &Paragraph| {
        !p.stored_text_partition_is_dirty()
            && !p.cell_format_vpos_dirty
            && !p.line_segs.iter().any(|line| {
                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || line.line_height <= 0
            })
    };
    let v_off = i64::from(crate::renderer::float_placement::signed_hwpunit(
        table.common.vertical_offset,
    ));
    if table.common.treat_as_char
        || !matches!(table.common.text_wrap, TextWrap::Square)
        || !matches!(table.common.vert_rel_to, VertRelTo::Para)
        || table.common.vert_align != VertAlign::Top
        || table.caption.is_some()
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
        || v_off < 0
        || !stored(para)
        || para
            .controls
            .iter()
            .filter(|control| matches!(control, Control::Table(_)))
            .count()
            != 1
    {
        return None;
    }
    let next_first = next.filter(|next| stored(next))?.line_segs.first()?;
    let line = crate::renderer::layout::control_line_seg_index(para, control_index)?;
    if line == 0 || line + 1 != para.line_segs.len() {
        return None;
    }
    let anchor = para.line_segs.get(line)?;
    // 오프셋이 앵커 줄의 전진을 지나야 표가 그 줄 아래에서 시작한다.
    if v_off < i64::from(anchor.line_height) + i64::from(anchor.line_spacing.max(0)) {
        return None;
    }
    let frame = v_off
        + i64::from(table.outer_margin_top)
        + i64::from(table.common.height)
        + i64::from(table.outer_margin_bottom);
    (i64::from(next_first.vertical_pos) - i64::from(anchor.vertical_pos) == frame).then_some(line)
}

/// 한 줄 글 host 의 저장 줄이 전폭이고 문단 기준 어울림 표의 바깥 폭이 그 줄 폭 이상인 형상.
///
/// 표 옆에 글 띠가 없으면 어울림 표의 글줄은 표 위나 아래에만 놓인다 — 문단 기준
/// 자리차지 표와 같은 배치다. 저장 줄이 띠 폭이 아니라 단 전폭(`cs = 0`)으로 남은 것이 그
/// 증거다. 경찰대학 발전방안 36쪽 pi=134(제목 줄 뒤 오프셋 1944 의 표, 폭 36625 + 여백 566 >
/// 줄 폭 36848)와 38~39쪽 pi=141(오프셋 314 의 표 아래로 간 「주:」 줄)이 이 형상이다.
pub(crate) fn stored_full_width_square_single_line_host(para: &Paragraph, table: &Table) -> bool {
    use crate::model::shape::{TextWrap, VertRelTo};
    if table.common.treat_as_char
        || !matches!(table.common.text_wrap, TextWrap::Square)
        || !matches!(table.common.vert_rel_to, VertRelTo::Para)
        || table.caption.is_some()
        || crate::renderer::float_placement::signed_hwpunit(table.common.vertical_offset) < 0
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || !crate::renderer::float_placement::para_has_non_whitespace_text(para)
    {
        return false;
    }
    let [line] = para.line_segs.as_slice() else {
        return false;
    };
    let outer_width = i64::from(table.common.width)
        + i64::from(table.outer_margin_left)
        + i64::from(table.outer_margin_right);
    line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && line.line_height > 0
        && line.column_start == 0
        && line.segment_width > 0
        && outer_width >= i64::from(line.segment_width)
}

/// 어울림 표 뒤에 글자처럼 취급 표 한 개를 품은 글줄이 표 바깥 상자 아래로 밀린 형상.
///
/// 표가 단 폭을 거의 다 차지하면 그 옆에 글줄 자리가 없다. 저장 줄이 `앞 문단 끝 + 오프셋 +
/// 바깥 여백 + 높이 + 위아래 캡션` 과 정확히 같을 때만 받아들인다. 산업활동동향 32쪽 pi=257:
/// 앞 끝 15603 + 241 + 20773 + 캡션 1500 + 567 = 38684.
pub(crate) fn stored_square_table_pushes_inline_table_line(
    prev: &Paragraph,
    prev_spacing_after_hu: i32,
    para: &Paragraph,
    dpi: f64,
) -> bool {
    use crate::model::control::Control;
    use crate::model::shape::TextWrap;
    matches!(para.controls.first(), Some(Control::Table(table))
        if matches!(table.common.text_wrap, TextWrap::Square))
        && stored_float_band_above_inline_table_hu(prev, prev_spacing_after_hu, para, dpi).is_some()
}

/// 떠 있는 표 바로 아래에 글자처럼 취급 표의 저장 줄이 놓인 문단에서, 문단 원점부터 그 줄까지
/// 표가 차지하는 높이(HU). 쪽 나눔은 이 띠를 먼저 채운 뒤 줄을 놓는다.
pub(crate) fn stored_float_band_above_inline_table_hu(
    prev: &Paragraph,
    prev_spacing_after_hu: i32,
    para: &Paragraph,
    dpi: f64,
) -> Option<i64> {
    use crate::model::control::Control;
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    let [Control::Table(table), Control::Table(inline)] = para.controls.as_slice() else {
        return None;
    };
    let ([line], Some(last)) = (para.line_segs.as_slice(), prev.line_segs.last()) else {
        return None;
    };
    let stored = |p: &Paragraph, line: &LineSeg| {
        !p.stored_text_partition_is_dirty()
            && !p.cell_format_vpos_dirty
            && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && line.line_height > 0
    };
    let offset = crate::renderer::float_placement::signed_hwpunit(table.common.vertical_offset);
    if !inline.common.treat_as_char
        || table.common.treat_as_char
        || !matches!(
            table.common.text_wrap,
            TextWrap::Square | TextWrap::TopAndBottom
        )
        || !matches!(table.common.vert_rel_to, VertRelTo::Para)
        || table.common.vert_align != VertAlign::Top
        || offset < 0
        || crate::renderer::float_placement::para_has_non_whitespace_text(para)
        || !stored(para, line)
        || !stored(prev, last)
        || line.column_start != 0
    {
        return None;
    }
    let prev_end = i64::from(last.vertical_pos)
        + i64::from(last.line_height)
        + i64::from(last.line_spacing)
        + i64::from(prev_spacing_after_hu);
    let extent = i64::from(offset)
        + i64::from(table.outer_margin_top)
        + i64::from(table.common.height)
        + crate::renderer::layout::vertical_caption_hu(&table.caption, dpi)
        + i64::from(table.outer_margin_bottom);
    (prev_end >= 0 && extent > 0 && prev_end + extent == i64::from(line.vertical_pos))
        .then_some(extent)
}

/// 쪽을 넘어 나뉜 문단 기준 자리차지 표의 빈 host 줄이 끝 조각 뒤에 놓이지 않은 형상.
///
/// host 줄이 끝 조각 아래에 있으면 바로 뒤 문단은 그 줄 뒤에 온다 — 저장 사다리가
/// `다음 줄 = host 줄 + 줄 높이 + 줄간격(+ 문단 뒤 간격)` 이다. 이 등식이 깨지면 host 줄은
/// 표가 시작한 쪽에 남은 것이고 문단 뒤 간격도 그 줄과 함께 끝난다. 끝 조각 뒤에는 host
/// 문단의 줄도 뒤 간격도 다시 오지 않는다.
/// 경찰대학 발전방안 72~73쪽 pi=281: host 50170(72쪽), 다음 문단 48006(73쪽) = 끝 조각
/// 2~10행의 저장 높이 합 그대로. 70~71쪽 pi=276: host 44040(70쪽), 다음 문단 48728(71쪽,
/// 끝 조각 아래끝). 한/글 2020 Print 는 두 곳 모두 끝 조각 바로 아래에서 다음 표를 시작한다.
pub(crate) fn stored_empty_host_line_not_after_split_tail(
    para: &Paragraph,
    next: Option<&Paragraph>,
    table: &Table,
    host_spacing_after_hu: i32,
) -> bool {
    fn stored_first(paragraph: &Paragraph) -> Option<&LineSeg> {
        if paragraph.stored_text_partition_is_dirty() || paragraph.cell_format_vpos_dirty {
            return None;
        }
        let line = paragraph.line_segs.first()?;
        (line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && line.line_height > 0)
            .then_some(line)
    }
    if !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        || crate::renderer::float_placement::para_has_non_whitespace_text(para)
        || para.line_segs.len() != 1
        || !matches!(
            para.controls.as_slice(),
            [crate::model::control::Control::Table(_)]
        )
    {
        return false;
    }
    let (Some(host), Some(following)) = (stored_first(para), next.and_then(stored_first)) else {
        return false;
    };
    let residual = i64::from(following.vertical_pos)
        - i64::from(host.vertical_pos)
        - i64::from(host.line_height)
        - i64::from(host.line_spacing);
    residual.abs() > 1 && (residual - i64::from(host_spacing_after_hu.max(0))).abs() > 1
}

/// 저장된 줄이 host 줄과 다음 문단 사이에 문단 뒤 간격을 두었는가.
///
/// 한/글은 나뉜 표의 마지막 조각 뒤에서 문단 뒤 간격을 두지 않는다(#11234). 원본 저장 줄이 간격을
/// 증언하는 문서만 그 간격을 지킨다. `spacing_hu`는 host 의 뒤 간격과 다음 문단의 앞 간격이다.
pub(crate) fn stored_lines_keep_host_after(
    para: &Paragraph,
    next: Option<&Paragraph>,
    spacing_hu: (i32, i32),
) -> bool {
    let (Some(host), Some(following)) = (
        para.line_segs.last(),
        next.and_then(|next| next.line_segs.first()),
    ) else {
        return false;
    };
    let residual = i64::from(following.vertical_pos)
        - i64::from(host.vertical_pos)
        - i64::from(host.line_height)
        - i64::from(host.line_spacing);
    let (after, before) = (i64::from(spacing_hu.0), i64::from(spacing_hu.1));
    [host, following]
        .iter()
        .all(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && line.line_height > 0)
        && ((residual - after).abs() <= 1 || (residual - after - before).abs() <= 1)
}

/// 쪽을 넘어 나뉜 표가 첫 행을 줄여 첫 조각으로 저장한 높이(HU).
///
/// 한/글은 나뉜 표의 개체 높이에 첫 조각의 높이를 저장한다(경찰대학 발전방안: pi=281 은
/// 2276 = 0·1행, pi=282 는 4899 = 0~2행 3228 + 3행의 앞 1671, pi=163 은 22290 = 0~12행
/// 20911 + 13행의 앞 1379). 저장 높이가 첫 행의 저장 높이보다 작으면 원본은 첫 행을 그
/// 높이로 줄여 앞 쪽에 두고 나머지 행을 다음 쪽으로 넘긴 것이다 — 58쪽 pi=234: 첫 행 2148,
/// 저장 높이 1516, 한/글 2020 Print 의 머리 행 20.2px(=1516HU), 다음 쪽은 1행부터 시작한다.
/// 한 쪽에 통째로 놓인 표는 개체 높이가 모든 행의 합이라 이 형상이 되지 않는다.
pub(crate) fn stored_truncated_head_row_hu(table: &Table) -> Option<i32> {
    use crate::model::table::TablePageBreak;
    if table.common.treat_as_char
        || table.row_count < 2
        || matches!(table.layout_page_break(), TablePageBreak::None)
        || table.caption.is_some()
    {
        return None;
    }
    let stored = i32::try_from(table.common.height).ok().filter(|h| *h > 0)?;
    let mut head_cells = table
        .cells
        .iter()
        .filter(|cell| cell.row == 0 && cell.row_span == 1);
    // 첫 행의 칸 글이 쪽 경계에서 나뉘어 저장됐으면 그 행은 줄어든 것이 아니라 내용에서
    // 갈린 것이다 — 남은 높이(칸 선언 − 첫 조각)가 다음 쪽으로 이어진다(#8481 137·138쪽).
    if head_cells.clone().any(stored_cell_ladder_rewinds) {
        return None;
    }
    // 첫 행 칸의 문단 기준 자리차지 그림이 저장 첫 조각에 들지 않으면 그 행은 줄어든 것이
    // 아니라 그림 앞에서 갈린 것이다 — 첫 조각은 빈 칸으로 남고 그림은 다음 쪽 조각이
    // 소유한다(HACCP 연구보고서 41·42쪽 pi=653: 개체 높이 24471, 첫 행 33261, 그림 32421.
    // 한/글 2020 Print 는 41쪽에 326px 빈 칸, 42쪽 맨 위에 그림을 담은 436px 조각을 둔다).
    if head_cells
        .clone()
        .any(|cell| stored_cell_block_exceeds_frame(table, cell, stored))
    {
        return None;
    }
    let first_row = head_cells
        .by_ref()
        .map(|cell| i32::try_from(cell.height).unwrap_or(i32::MAX))
        .max()?;
    (stored < first_row).then_some(stored)
}

/// 칸 문단에 앵커된 자리차지 그림이 칸 위아래 안 여백을 뺀 `frame` 에 들지 않는다.
fn stored_cell_block_exceeds_frame(
    table: &Table,
    cell: &crate::model::table::Cell,
    frame: i32,
) -> bool {
    let inner = i64::from(frame) - i64::from(cell.effective_vertical_padding_hu(&table.padding));
    cell.paragraphs.iter().any(|paragraph| {
        paragraph.controls.iter().any(|control| {
            matches!(control, crate::model::control::Control::Picture(picture)
                if crate::renderer::float_placement::is_para_topbottom_float(&picture.common)
                    && i64::from(picture.common.height) > inner)
        })
    })
}

/// 한 행짜리 RowBreak 표의 개체 높이가 첫 조각 높이라는 저장 증거.
///
/// 개체 높이가 칸 선언보다 작고, 다음 문단의 저장 첫 줄이 host 보다 위로 되감겨 쪽 위끝이
/// 아닌 자리에서 시작하며, 그 자리가 남은 칸 선언과 바깥 위·아래 여백을 담으면 그 줄 위에는
/// 이 표의 끝 조각만 놓인다. 끝 조각이 남은 선언보다 큰 것은 넘어간 개체가 조각을 키운
/// 경우다(HACCP 연구보고서 42~43쪽 pi=663 1×1: 칸 41751, 개체 3858, pi=664 저장 38459 =
/// 37893 + 283 + 283. 44~45쪽 pi=684: 칸 29016, 개체 7265, pi=685 저장 32828 = 안 여백 282 +
/// 그림 31980 + 283 + 283 — 한/글 2020 Print 의 첫 조각은 51px·97px 로 개체 높이와 같다).
pub(crate) fn stored_single_row_first_frame(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
) -> bool {
    use crate::model::table::TablePageBreak;
    let [cell] = table.cells.as_slice() else {
        return false;
    };
    let ([anchor], [tail]) = (host.line_segs.as_slice(), successor.line_segs.as_slice()) else {
        return false;
    };
    if table.row_count != 1
        || table.common.treat_as_char
        || !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.caption.is_some()
        || table.common.height == 0
        || cell.dirty_flag
        || cell.height >= 0x8000_0000
        || table.common.height >= cell.height
        || host.controls.len() != 1
        || !successor.controls.is_empty()
        || host.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || successor.cell_format_vpos_dirty
        || [anchor, tail]
            .iter()
            .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        || tail.vertical_pos <= 0
        || tail.vertical_pos >= anchor.vertical_pos
    {
        return false;
    }
    let closing = i64::from(tail.vertical_pos)
        - i64::from(table.outer_margin_top)
        - i64::from(table.outer_margin_bottom);
    closing >= i64::from(cell.height) - i64::from(table.common.height)
}

/// 마지막 행의 칸 안에서 저장 줄 사다리가 되감긴 형상 — 원본이 그 행을 쪽 경계에서 나눴다.
///
/// 한 쪽에 통째로 놓인 칸은 문단·줄의 저장 위치가 아래로만 늘어난다. 칸 글이 다음 쪽으로
/// 이어지면 한/글은 넘어간 줄을 새 조각의 위끝(0)부터 다시 저장한다. 이때 개체 높이는 첫
/// 조각의 높이다(`stored_truncated_head_row_hu` 와 같은 저장 규칙).
/// 경찰대학 발전방안 67~68쪽 pi=267: 10행 칸 "관서실습Ⅰ 2 / (생활안전)" 의 두 문단이 모두
/// vpos 0, 행 높이 3016, 개체 높이 51325 = 0~9행 49322 + 10행의 앞 2003. 한/글 2020 Print 는
/// "(생활안전)" 줄을 68쪽 맨 위 조각에 둔다(다음 문단 pi=268 의 저장 vpos 1356).
/// 한 행 표도 그 행이 마지막 행이다. 소방시설공사 표준도급계약서 1쪽 표는 칸 끝 서명 표의 줄이
/// 55440 에서 0 으로 되감기고, 한/글 2020 Print 는 서명 표를 2쪽 맨 위 조각에 둔다(#11062).
pub(crate) fn stored_last_row_split_inside_cell(table: &Table) -> bool {
    use crate::model::table::TablePageBreak;
    if table.common.treat_as_char || matches!(table.layout_page_break(), TablePageBreak::None) {
        return false;
    }
    table
        .cells
        .iter()
        .filter(|cell| u32::from(cell.row) + u32::from(cell.row_span) == u32::from(table.row_count))
        .any(stored_cell_ladder_rewinds)
}

/// 어느 행이든 칸 안에서 쪽이 나뉜 저장 형상 — 개체 높이가 표 전체가 아니라 첫 조각의 높이다.
///
/// 나뉜 행이 마지막 행일 필요는 없다. 우편법 시행규칙 개정안 6쪽의 21행 서식 표는 19행 칸의
/// 저장 줄이 6000 까지 내려간 뒤 마지막 문단에서 0 으로 되감기고, 한/글 2020 Print 는 그 줄과
/// 20행을 7쪽에 두면서 앞 행을 모두 선언 높이로 그린다(#11116).
///
/// 마지막 행이 아닌 행은 위치가 실제로 위로 되감긴 줄만 증거로 삼는다. 같은 위치의 줄은
/// 어울림 개체의 양옆에 나뉜 한 줄일 수 있고, 칸 안에서 여러 단으로 흐르는 글은 다음
/// 단의 첫 줄이 되감기므로 쪽 나눔의 증거가 아니다.
pub(crate) fn stored_row_split_inside_cell(table: &Table) -> bool {
    use crate::model::control::Control;
    use crate::model::table::TablePageBreak;
    if stored_last_row_split_inside_cell(table) {
        return true;
    }
    if table.common.treat_as_char || matches!(table.layout_page_break(), TablePageBreak::None) {
        return false;
    }
    table.cells.iter().any(|cell| {
        let has_columns = cell.paragraphs.iter().any(|paragraph| {
            paragraph
                .controls
                .iter()
                .any(|control| matches!(control, Control::ColumnDef(def) if def.column_count > 1))
        });
        let mut lines = cell
            .paragraphs
            .iter()
            .flat_map(|paragraph| paragraph.line_segs.iter())
            .map(|line| line.vertical_pos);
        let mut previous = lines.next();
        !has_columns
            && stored_cell_ladder_rewinds(cell)
            && lines.any(|position| {
                previous
                    .replace(position)
                    .is_some_and(|prev| position < prev)
            })
    })
}

/// 칸의 저장 줄 사다리가 앞 줄 위치 이하로 되감기는지 — 칸 글이 쪽 경계에서 나뉜 증거다.
fn stored_cell_ladder_rewinds(cell: &crate::model::table::Cell) -> bool {
    let mut previous: Option<i32> = None;
    for paragraph in &cell.paragraphs {
        if paragraph.stored_text_partition_is_dirty() || paragraph.cell_format_vpos_dirty {
            return false;
        }
        for line in &paragraph.line_segs {
            if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || line.line_height <= 0 {
                return false;
            }
            if previous.is_some_and(|prev| line.vertical_pos <= prev) {
                return true;
            }
            previous = Some(line.vertical_pos);
        }
    }
    false
}

/// 글 없는 host 의 저장 줄이 쪽을 넘어 나뉜 문단 기준 어울림 표의 **끝 조각 아래**에 있는 형상.
///
/// 표가 앞 문단과 같은 쪽에서 시작해 다음 쪽으로 이어지면 host 줄은 표를 따라 다음 쪽으로
/// 넘어가 저장 위치가 앞 문단보다 위로 되감긴다. 되감긴 줄이 쪽 위끝(0)이 아니라 표 바깥
/// 여백보다 아래에 저장됐으면 그 줄 위에 놓일 수 있는 것은 자기 표의 끝 조각뿐이다 — 앞
/// 문단들은 앞 쪽에 있다. 표 옆 차선이나 표 위에 놓인 줄은 문단이 시작한 쪽에 저장된다.
/// 경찰대학 발전방안 44~45쪽 pi=163: 앞 문단 25260(44쪽), host 20646(45쪽) = 끝 조각 20363
/// + 아래 여백 283, 다음 문단 23346 = 20646 + 1100 + 1100 + 500.
pub(crate) fn stored_split_square_host_line_below(
    prev: &Paragraph,
    para: &Paragraph,
    table: &Table,
) -> bool {
    use crate::model::paragraph::ColumnBreakType;
    use crate::model::shape::{TextWrap, VertRelTo};
    use crate::model::table::TablePageBreak;
    if !matches!(table.common.text_wrap, TextWrap::Square)
        || !matches!(table.common.vert_rel_to, VertRelTo::Para)
        || table.caption.is_some()
        || matches!(table.layout_page_break(), TablePageBreak::None)
        || para.column_type != ColumnBreakType::None
        || crate::renderer::float_placement::signed_hwpunit(table.common.vertical_offset) != 0
    {
        return false;
    }
    let Some(host_vpos) = pushed_host_line_vpos_hu(para, table) else {
        return false;
    };
    let Some(last) = prev.line_segs.last() else {
        return false;
    };
    if prev.stored_text_partition_is_dirty()
        || prev.cell_format_vpos_dirty
        || last.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || last.line_height <= 0
    {
        return false;
    }
    host_vpos < i64::from(last.vertical_pos)
        && host_vpos > i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom)
}

fn pushed_host_line_vpos_hu(para: &Paragraph, table: &Table) -> Option<i64> {
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    if table.common.treat_as_char
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
        || !para.text.trim().is_empty()
        || para
            .controls
            .iter()
            .filter(|control| matches!(control, crate::model::control::Control::Table(_)))
            .count()
            != 1
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || host.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || host.vertical_pos < 0
    {
        return None;
    }
    Some(i64::from(host.vertical_pos))
}

/// host 줄에 표 말고 그 줄에 그려지는 개체(글자처럼 취급 도형·그림, 각주 등)가 없으면
/// 참이다. 그런 개체가 있으면 host 줄은 내용으로 그려지는 줄이라 표 아래의 빈 점유 상자로
/// 예약하지 않는다(hy-001 2쪽: 표 뒤 host 줄의 로고 도형이 줄 높이만큼 한 번 더 내려간다).
pub(crate) fn pushed_host_line_is_blank(para: &Paragraph) -> bool {
    use crate::model::control::Control;
    para.controls.iter().all(|control| {
        matches!(
            control,
            Control::Table(_)
                | Control::SectionDef(_)
                | Control::ColumnDef(_)
                | Control::Header(_)
                | Control::Footer(_)
                | Control::PageNumberPos(_)
                | Control::PageNumCtrl(_)
                | Control::NewNumber(_)
                | Control::Bookmark(_)
                | Control::IndexMark(_)
                | Control::PageHide(_)
                | Control::HiddenComment(_)
        )
    })
}

/// 글자 없는 host 에서 줄 나눔 뒤 줄에 앵커된 문단 기준 자리차지 표의 앵커 줄 위치(문단 첫
/// 줄 기준 HU). 한/글은 표를 앵커 줄 자리(앞 줄들의 끝)에 두고 앵커 줄은 표 뒤로 보낸다.
/// 앞 줄은 줄 나눔만 담아도 자기 줄 높이와 줄간격을 점유한다(07362 344쪽 pi=2915: 줄0
/// 30180 + 1100 + 772 = 32052, 위 여백 283 을 더한 한/글 표 윗변 32335; 표가 쪽을 넘어
/// 나뉘어 앵커 줄1 은 다음 쪽 24644 로 되감겨 저장됐다).
///
/// 앵커 줄이 표 아래로 밀린 저장 증거가 있을 때만 돌려준다 — 앵커 줄이 앞 줄 끝 + 표
/// 바깥 상자에 정확히 저장됐거나, 표가 나뉘어 앵커 줄이 다음 쪽으로 되감겼을 때다.
pub(crate) fn stored_line_break_lead_offset_hu(
    para: &Paragraph,
    table: &Table,
    control_index: usize,
) -> Option<i32> {
    use crate::model::control::Control;
    use crate::model::shape::VertAlign;
    if table.common.treat_as_char
        || !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        || table.common.vert_align != VertAlign::Top
        || table.common.vertical_offset != 0
        || table.caption.is_some()
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
        || para
            .text
            .chars()
            .any(|ch| !ch.is_whitespace() && !ch.is_control())
        || !para.text.contains('\n')
        || !matches!(para.controls.as_slice(), [Control::Table(_)])
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para.line_segs.len() < 2
        || para.line_segs.iter().any(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.line_height <= 0
                || line.line_spacing < 0
        })
    {
        return None;
    }
    let line = crate::renderer::layout::control_line_seg_index(para, control_index)?;
    if line == 0 {
        return None;
    }
    let lines = para.line_segs.get(..=line)?;
    let advance = |seg: &LineSeg| i64::from(seg.line_height) + i64::from(seg.line_spacing);
    // 앵커 줄 앞 줄들은 같은 쪽의 연속 사다리여야 한다.
    if lines[..line].windows(2).any(|pair| {
        i64::from(pair[1].vertical_pos) != i64::from(pair[0].vertical_pos) + advance(&pair[0])
    }) {
        return None;
    }
    let previous = &lines[line - 1];
    let previous_end = i64::from(previous.vertical_pos) + advance(previous);
    let anchor = i64::from(lines[line].vertical_pos);
    let frame = i64::from(table.outer_margin_top)
        + i64::from(table.common.height)
        + i64::from(table.outer_margin_bottom);
    let pushed = anchor == previous_end + frame;
    let rewound = anchor < i64::from(previous.vertical_pos);
    if !(pushed || rewound) {
        return None;
    }
    i32::try_from(previous_end - i64::from(lines[0].vertical_pos)).ok()
}

/// 문단의 자리차지 표가 저장 줄 좌표에서 차지한 아래끝(HWPUNIT). 여럿이면 가장 아래다.
pub(crate) fn float_table_band_bottom(host: &Paragraph) -> Option<i32> {
    let top = host.line_segs.first()?.vertical_pos;
    host.controls
        .iter()
        .filter_map(|control| match control {
            crate::model::control::Control::Table(table)
                if crate::renderer::float_placement::is_para_topbottom_float(&table.common) =>
            {
                let height = i32::try_from(table.common.height).ok()?;
                let offset =
                    crate::renderer::float_placement::signed_hwpunit(table.common.vertical_offset);
                Some(
                    top.saturating_add(offset)
                        .saturating_add(height)
                        .saturating_add(i32::from(table.outer_margin_top))
                        .saturating_add(i32::from(table.outer_margin_bottom)),
                )
            }
            _ => None,
        })
        .max()
}

/// 문단의 줄마다 다음 줄까지 비운 높이(HWPUNIT). 앞 문단의 자리차지 표를 비켜 간 줄에서만 0보다 크다. 표 아래에
/// 자리가 없어 다음 쪽 원점에 적힌 줄은 표 아래끝까지를 센다.
pub(crate) fn heights_skipped_between_lines<'a>(
    previous: Option<&Paragraph>,
    para: &'a Paragraph,
) -> impl Iterator<Item = i32> + 'a {
    let float_bottom = previous.and_then(float_table_band_bottom);
    para.line_segs.windows(2).map(move |pair| {
        let end = pair[0]
            .vertical_pos
            .saturating_add(pair[0].line_height)
            .saturating_add(pair[0].line_spacing);
        let next = match float_bottom {
            Some(bottom)
                if pair[1].vertical_pos == 0
                    && pair[0].vertical_pos > 0
                    && end.saturating_add(pair[1].line_height) <= bottom =>
            {
                bottom
            }
            _ => pair[1].vertical_pos,
        };
        next.saturating_sub(end).max(0)
    })
}
