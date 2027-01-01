//! 재조판 흐름과 저장 축 재시작에서 실제로 소비할 문단 간격.
//! 합성 줄의 vpos는 앞 간격을 버릴 근거가 아니며, 부분 문단은 첫 조각만 소비한다.

use crate::model::paragraph::Paragraph;
use crate::renderer::layout::ParagraphVerticalSpacing;
use crate::renderer::style_resolver::ResolvedParaStyle;
use crate::renderer::style_resolver::ResolvedStyleSet;

pub(crate) fn plain_text_spacing(
    para: &Paragraph,
    style: Option<&ResolvedParaStyle>,
    start_line: usize,
) -> Option<ParagraphVerticalSpacing> {
    if !para
        .controls
        .iter()
        .all(crate::renderer::composer::control_is_width_neutral_marker)
        || !crate::renderer::para_has_no_stored_line_segs(para)
    {
        return None;
    }
    Some(ParagraphVerticalSpacing {
        before: if start_line == 0 {
            style.map_or(0.0, |s| s.spacing_before)
        } else {
            0.0
        },
        after: style.map_or(0.0, |s| s.spacing_after),
    })
}

/// 단 상단의 본문과 인라인 수식이 공유하는 원본 앞 간격이다.
pub(crate) fn top_inline_equation_spacing(
    para: &Paragraph,
    style: Option<&ResolvedParaStyle>,
    dpi: f64,
) -> Option<ParagraphVerticalSpacing> {
    use crate::model::control::Control;
    use crate::model::paragraph::LineSeg;

    let style = style?;
    let is_inline_equation = |control: &Control| {
        matches!(control, Control::Equation(eq) if eq.common.treat_as_char
            && eq.attr & crate::model::control::EQUATION_LINE_MODE_BIT == 0
            && eq.eqedit & crate::model::control::EQUATION_LINE_MODE_BIT == 0)
    };
    if style.spacing_before <= 0.0
        || para.text.trim().is_empty()
        || !para.controls.iter().any(is_inline_equation)
        || !para.controls.iter().all(|control| {
            is_inline_equation(control)
                || crate::renderer::composer::control_is_width_neutral_marker(control)
        })
    {
        return None;
    }

    let no_stored_lines = crate::renderer::para_has_no_stored_line_segs(para);
    let stored_before_matches = !para.stored_text_partition_is_dirty()
        && para.line_segs.first().is_some_and(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && para
                    .source_line_seg_vertical_pos
                    .as_ref()
                    .and_then(|positions| positions.first().copied())
                    .unwrap_or(line.vertical_pos)
                    == crate::renderer::px_to_hwpunit(style.spacing_before, dpi)
        });
    (no_stored_lines || stored_before_matches).then_some(ParagraphVerticalSpacing {
        before: style.spacing_before,
        after: style.spacing_after,
    })
}

/// 첫 저장 줄이 옛 축에 남고 다음 줄이 새 쪽 축에서 시작한 경우의 간격.
/// 호출자가 두 문단의 실제 단 소유와 첫 항목 여부를 확인한다.
///
/// 저장된 쪽 경계가 다음 문단 안에 있고(다음 문단의 줄 사다리가 되감긴다) 첫 줄의 저장
/// 자리가 본문 아래로 넘치면 그 저장 자리는 어느 쪽에서도 쓸 수 없다. 한/글은 이 문단을
/// 새 쪽에 다시 조판하며 앞 간격을 남긴다.
pub(crate) fn stored_axis_restart_spacing(
    first: &Paragraph,
    next: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
    body_height: f64,
) -> Option<ParagraphVerticalSpacing> {
    let valid = |para: &Paragraph| {
        !para.stored_text_partition_is_dirty()
            && para.controls.is_empty()
            && !para.line_segs.is_empty()
            && para.line_segs.iter().all(|line| {
                line.vertical_pos >= 0
                    && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
    };
    if first.line_segs.len() != 1 || !valid(first) || !valid(next) {
        return None;
    }
    let first_style = styles.para_styles.get(first.para_shape_id as usize)?;
    let next_style = styles.para_styles.get(next.para_shape_id as usize)?;
    let first_line = &first.line_segs[0];
    let next_line = &next.line_segs[0];
    let expected_next = crate::renderer::px_to_hwpunit(first_style.spacing_before, dpi)
        .saturating_add(first_line.line_height)
        .saturating_add(first_line.line_spacing)
        .saturating_add(crate::renderer::px_to_hwpunit(
            next_style.spacing_before,
            dpi,
        ));
    let body_hu = crate::renderer::px_to_hwpunit(body_height, dpi);
    let displaced_from_saved_page = first_line.vertical_pos <= body_hu
        && first_line
            .vertical_pos
            .saturating_add(first_line.line_height)
            > body_hu
        && next
            .line_segs
            .windows(2)
            .any(|pair| pair[1].vertical_pos < pair[0].vertical_pos);
    (first_style.spacing_before > 0.0
        && first_line.vertical_pos > next_line.vertical_pos
        && (next_line.vertical_pos == expected_next || displaced_from_saved_page))
        .then_some(ParagraphVerticalSpacing {
            before: first_style.spacing_before,
            after: first_style.spacing_after,
        })
}
