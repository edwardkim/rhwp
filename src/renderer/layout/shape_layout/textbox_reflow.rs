//! 변환된 글상자의 무효화된 줄 구분은 공통 문단 재조판으로 결정한다.

use crate::model::paragraph::Paragraph;
use crate::renderer::composer::{
    compose_paragraph_in_context, estimate_composed_line_width, reflow_line_segs, ParagraphBox,
};
use crate::renderer::hwpunit_to_px;
use crate::renderer::style_resolver::ResolvedStyleSet;

pub(super) fn in_frame(
    paragraph: &mut Paragraph,
    available_width: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    let style = styles.para_styles.get(paragraph.para_shape_id as usize);
    let paragraph_box = ParagraphBox::content_for_style(available_width, style, dpi);
    if !paragraph_box.is_usable() {
        return;
    }
    // 호출자는 행렬·높이 변화로 저장 구분을 무효화한 경로다. 가로 키가
    // 같다는 이유로 그 구분을 다시 수용하지 않는다. 줄 합침의 별도 px 여유
    // 없이 공통 채움의 실제 글자 폭과 문단 여백으로 다시 구성한다.
    reflow_line_segs(paragraph, paragraph_box, styles, dpi);
}

/// 저장 줄을 다른 글자 폭으로 나눈 것으로 볼 때 새 줄에 남아야 하는 폭.
#[derive(Clone, Copy)]
pub(super) enum MinimumRoom {
    /// 폭 측정의 차이를 넘는 평균 글자 하나.
    AverageCharacter,
    /// 들어가기만 하면 된다.
    Any,
}

/// 저장된 줄 구분이 지금 폭에서 나온 것일 수 없을 만큼 자리를 남기는가.
///
/// 줄을 나누는 까닭은 다음 어절이 들어가지 않는 것뿐이다. 지금 폭에서 다시 나눈 줄이 저장 줄보다
/// 많은 글을 담고도 평균 글자 하나보다 넓게 남으면, 저장 줄은 다른 글자 폭으로 나눈 것이다.
/// 남는 폭이 그보다 좁으면 글자 폭 측정의 차이일 수 있으므로 저장 줄을 믿는다.
pub(super) fn stored_rows_leave_room(
    paragraph: &Paragraph,
    available_width: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
    minimum: MinimumRoom,
) -> bool {
    if paragraph.line_segs.len() < 2 || !paragraph.controls.is_empty() {
        return false;
    }
    let mut folded = paragraph.clone();
    in_frame(&mut folded, available_width, styles, dpi);
    let Some(row) = folded
        .line_segs
        .iter()
        .zip(&paragraph.line_segs)
        .position(|(new, stored)| new.text_start != stored.text_start)
        .or_else(|| {
            (folded.line_segs.len() != paragraph.line_segs.len())
                .then_some(folded.line_segs.len().min(paragraph.line_segs.len()))
        })
    else {
        return false;
    };
    // 처음 달라진 경계의 앞 줄이 저장 줄보다 많이 담았을 때만 본다.
    let pulls_text_up = match (folded.line_segs.get(row), paragraph.line_segs.get(row)) {
        (Some(new), Some(stored)) => new.text_start > stored.text_start,
        (None, Some(_)) => true,
        _ => false,
    };
    if row == 0 || !pulls_text_up {
        return false;
    }
    let composed = compose_paragraph_in_context(&folded, styles);
    let (Some(line), Some(segment)) = (composed.lines.get(row - 1), folded.line_segs.get(row - 1))
    else {
        return false;
    };
    let characters: usize = line.runs.iter().map(|run| run.text.chars().count()).sum();
    if characters == 0 || line.has_line_break {
        return false;
    }
    let indent = styles
        .para_styles
        .get(paragraph.para_shape_id as usize)
        .map_or(0.0, |style| style.indent);
    let hanging = if row == 1 { indent } else { -indent }.max(0.0);
    let used = estimate_composed_line_width(line, styles);
    let room = hwpunit_to_px(segment.segment_width, dpi) - hanging - used;
    match minimum {
        MinimumRoom::AverageCharacter => room > used / characters as f64,
        MinimumRoom::Any => room > 0.0,
    }
}

/// 저장된 줄의 글이 빈칸을 줄여도 지금 폭에 들어가지 않는가.
///
/// 저장 줄은 그때의 글자 폭으로 들어간 만큼만 담는다. 문단 모양의 빈칸 최솟값까지 줄여도
/// 넘치면 다른 글자 폭으로 나눈 줄이고, 한/글 인쇄는 글자를 눌러 담지 않고 다시 나눈다
/// (문서 #744 102쪽 장 제목: 저장 두 줄을 세 줄로 찍는다).
pub(super) fn stored_rows_overflow(
    paragraph: &Paragraph,
    available_width: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> bool {
    if paragraph.line_segs.len() < 2
        || !paragraph.controls.is_empty()
        || paragraph.text.contains(['\n', '\r', '\t'])
        || paragraph.stored_text_partition_is_dirty()
        || paragraph.cell_format_vpos_dirty
        || paragraph.line_segs.iter().any(|row| row.column_start != 0)
    {
        return false;
    }
    let style = styles.para_styles.get(paragraph.para_shape_id as usize);
    let frame = ParagraphBox::content_for_style(available_width, style, dpi);
    if !frame.is_usable() {
        return false;
    }
    let width = hwpunit_to_px(frame.width_hwp(), dpi);
    let shrink = style.map_or(0.0, |style| f64::from(style.condense_min_space) / 100.0);
    compose_paragraph_in_context(paragraph, styles)
        .lines
        .iter()
        .any(|line| {
            let mut visible = line.clone();
            while let Some(run) = visible.runs.last_mut() {
                run.text.truncate(run.text.trim_end_matches(' ').len());
                if !run.text.is_empty() {
                    break;
                }
                visible.runs.pop();
            }
            let mut solid = visible.clone();
            for run in &mut solid.runs {
                run.text.retain(|c| c != ' ');
            }
            let glyphs = estimate_composed_line_width(&solid, styles);
            let spaces = (estimate_composed_line_width(&visible, styles) - glyphs).max(0.0);
            glyphs + spaces * (1.0 - shrink) > width
        })
}

// 줄 수가 그대로인 경우 현재 안쪽 폭에서 계산한 글줄 경계만 반영한다.
// 저장 줄의 세로 기준선과 안 여백을 함께 바꾸면 글상자와 부모의 높이가 어긋난다.
pub(super) fn refold_preserving_row_geometry(
    paragraph: &mut Paragraph,
    available_width: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    let mut folded = paragraph.clone();
    in_frame(&mut folded, available_width, styles, dpi);
    if folded.line_segs.len() == paragraph.line_segs.len() {
        for (line, resolved) in paragraph.line_segs.iter_mut().zip(folded.line_segs) {
            line.text_start = resolved.text_start;
        }
    }
}

// 한컴 2020 Print는 구형 제목 글꼴의 마침표 채움이 넘칠 때 실제 쪽 번호를
// 다음 줄로 보낸다. 글상자 전체의 정렬 기준과 문단 사이에 저장된 간격을 보존한다.
pub(super) fn refold_print_leaders(
    source: &[Paragraph],
    width: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<Vec<Paragraph>> {
    use crate::renderer::composer::paragraph_flow_end;
    let is_leader = |p: &Paragraph| {
        let Some((title, number)) = p.text.rsplit_once("....") else {
            return false;
        };
        title.chars().any(char::is_alphabetic)
            && number
                .trim()
                .trim_start_matches('.')
                .trim()
                .parse::<u32>()
                .is_ok()
    };
    if width <= 0.0
        || !source.iter().any(is_leader)
        || source.iter().any(|p| {
            p.line_segs.len() != 1
                || !p.controls.is_empty()
                || p.stored_text_partition_is_dirty()
                || p.cell_format_vpos_dirty
                || p.text.contains(['\r', '\n', '\t'])
        })
    {
        return None;
    }
    let mut result = source.to_vec();
    let mut delta = 0i32;
    let mut changed = false;
    for (original, revised) in source.iter().zip(&mut result) {
        if is_leader(original) {
            let composed =
                crate::renderer::composer::compose_paragraph_in_context(original, styles);
            let row = composed.lines.first()?;
            if row.runs.iter().any(|run| {
                run.text.contains("....")
                    && super::super::text_measurement::is_headline_print_face(
                        &run.text_style(styles).font_family,
                    )
            }) {
                in_frame(revised, width, styles, dpi);
                if revised.line_segs.len() > 1 {
                    changed = true;
                } else {
                    revised.clone_from(original);
                }
            }
        }
        let mut y = original.line_segs[0].vertical_pos.checked_add(delta)?;
        for seg in &mut revised.line_segs {
            seg.vertical_pos = y;
            y = y
                .checked_add(seg.line_height)?
                .checked_add(seg.line_spacing)?;
        }
        delta = y.checked_sub(paragraph_flow_end(original)?)?;
    }
    changed.then_some(result)
}
