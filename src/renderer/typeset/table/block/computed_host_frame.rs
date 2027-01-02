//! 계산한 빈 글줄과 자리차지 표의 바깥 상자를 같은 원점에서 점유한다.

use super::BlockTableInput;
use crate::model::shape::{HorzAlign, HorzRelTo};
use crate::renderer::{
    float_placement::{
        computed_empty_table_host, computed_inline_line_float_host, signed_hwpunit,
        ParagraphFloatFlow, ParagraphFloatPlacement,
    },
    hwpunit_to_px,
};

pub(super) fn resolve(
    input: BlockTableInput<'_>,
    origin: f64,
    flow_bottom: f64,
    column_width: i32,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    let BlockTableInput {
        para,
        table,
        ft,
        fmt,
        styles,
        para_idx,
        paragraphs_all,
        ..
    } = input;
    // 실제 저장 줄의 원점은 다른 소유자가 검증한다. 계산 줄을 지우거나
    // 저장 줄로 승격하지 않고, 이미 format한 줄 점유를 그대로 함께 사용한다.
    let empty_host = computed_empty_table_host(para, table);
    // 글자처럼 취급한 표가 계산 줄을 채운 호스트도 같은 문단 위끝을 원점으로 쓴다.
    // 그 줄은 글자처럼 취급한 표 경로가 먼저 전진했으므로, 자리차지 표 뒤에 다시
    // 쌓지 않고 표의 바깥 상자와 줄 끝 중 아래쪽에서 문단을 닫는다.
    let inline_line_host = !empty_host && computed_inline_line_float_host(para, table);
    // 저장 줄이 증명한 빈 호스트도 자기 줄만 전진하고 표 상자를 띠로 남긴다. 뒤 글을 표 위
    // 틈에 먼저 채우는 순서([#8859])가 맡는 문단은 그 경로에 둔다.
    let stored_lines_above = !empty_host
        && !inline_line_host
        && paragraphs_all.get(para_idx + 1).is_some_and(|next| {
            crate::renderer::float_placement::stored_lines_fit_above_empty_host_table(
                para, next, table, styles, dpi,
            ) && crate::renderer::float_placement::empty_offset_float_deferred_text_ladder_hu(
                para, table, next,
            )
            .is_none()
        });
    if !empty_host && !inline_line_host && !stored_lines_above {
        return None;
    }
    let table_top = origin
        + ft.host_spacing.before
        + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi);
    // 첫 줄 들여쓰기가 있는 빈 줄은 표 옆에 서지 못하고 표 아래로 내려간다. 표 뒤 간격에 이미 든 그 줄의 끝에서
    // 문단이 닫히므로, 다음 문단은 글 뒤에 이어질 때처럼 자기 위 간격을 둔다.
    let line_below_table = empty_host
        && ft.host_spacing.host_line_tail > 0.0
        && styles
            .para_styles
            .get(para.para_shape_id as usize)
            .is_some_and(|style| style.indent > 0.0);
    let line_end = origin + fmt.total_height;
    // 내어쓰기 문단의 빈 줄은 양옆이 빈 좁은 표와 겹치면 표 아래로 내려가 한 줄을 차지한다
    // (문서 #506 1쪽: 단 왼쪽에서 32mm, 오른쪽 25mm가 비고 오프셋 0.9mm). 단 폭을 채우는 표에서는
    // 한컴 2020·2024 Print 모두 빈 줄이 따로 자리를 차지하지 않는다(docs354 문단 103, #11201 6번 표).
    let common = &table.common;
    let left = signed_hwpunit(common.horizontal_offset);
    let right = left + signed_hwpunit(common.width);
    let line_height = fmt.line_heights.first().copied().unwrap_or(0.0);
    let room_beside = matches!(common.horz_rel_to, HorzRelTo::Column | HorzRelTo::Para)
        && matches!(common.horz_align, HorzAlign::Left)
        && [
            left - i32::from(table.outer_margin_left),
            column_width - right - i32::from(table.outer_margin_right),
        ]
        .iter()
        .all(|room| hwpunit_to_px(*room, dpi) >= line_height);
    let hanging_line_below = empty_host
        && room_beside
        && ft.host_spacing.host_line_tail == 0.0
        && table_top < line_end
        && styles
            .para_styles
            .get(para.para_shape_id as usize)
            .is_some_and(|style| style.indent < 0.0);
    // 문단 아래 간격은 글줄 아래에 붙는다(`fmt.total_height`). 표의 바깥 상자에 다시 더하지 않는다. 줄이 표 아래로
    // 내려가 문단을 닫을 때는 그 줄 뒤의 간격이므로 남긴다.
    let line_spacing_after = if line_below_table {
        0.0
    } else {
        ft.host_spacing.spacing_after_only
    };
    let table_end = table_top + ft.effective_height + ft.host_spacing.after - line_spacing_after;
    let outer_box_top = table_top - hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
    if ![origin, table_top, outer_box_top, table_end, line_end]
        .iter()
        .all(|value| value.is_finite())
    {
        return None;
    }
    // 이 단에 다 들어가지 않는 표의 바깥 아래끝은 이 단의 좌표가 아니다. 나뉘는 표는 저장
    // 줄을 표 위에 싣는 분할 경로가 맡는다(#3637 문단 128: 표 높이 61602, 오프셋 7700).
    if stored_lines_above && table_end > flow_bottom + 0.5 {
        return None;
    }
    let flow = if inline_line_host || line_below_table || hanging_line_below {
        ParagraphFloatFlow::EmptyHost
    } else {
        ParagraphFloatFlow::ComputedEmptyHost {
            line_advance: fmt.total_height,
            outer_box_top,
        }
    };
    Some(ParagraphFloatPlacement {
        flow,
        anchor_y: origin,
        stored_host_origin: None,
        stored_successor_line_origin: None,
        table_left: None,
        table_top,
        // 같은 호스트의 줄과 표는 병렬 점유다. 둘의 높이를 합산하지 않는다.
        occupied_bottom: if hanging_line_below {
            table_end + fmt.total_height
        } else {
            table_end.max(line_end)
        },
    })
}
